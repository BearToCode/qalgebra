//! Expansion of `qmatrix!`, `qvector!` and `uvector!`.

use proc_macro2::{Literal, Span, TokenStream};
use quote::quote;
use syn::{
    Error, Expr, ExprLit, Ident, Lit, Result, Token, Type,
    parse::{Parse, ParseStream, discouraged::Speculative},
    punctuated::Punctuated,
};

/// An entry of a matrix or a vector.
pub enum Entry {
    /// `0` or `0.0` with no unit, a zero of whichever quantity the entry has.
    Zero(Expr),
    /// `2.0 second`, a value and its unit, as written in `q!`.
    Measure { value: Expr, unit: Ident },
    /// Any other expression.
    Value(Expr),
}

impl Parse for Entry {
    fn parse(input: ParseStream) -> Result<Self> {
        let value = input.parse()?;
        if input.peek(Ident) {
            let unit = input.parse()?;
            return Ok(Self::Measure { value, unit });
        }
        if is_zero(&value) {
            return Ok(Self::Zero(value));
        }
        Ok(Self::Value(value))
    }
}

/// Whether `value` is the number zero, written as `0` or `0.0`.
fn is_zero(value: &Expr) -> bool {
    let Expr::Lit(ExprLit { lit, .. }) = value else {
        return false;
    };
    match lit {
        Lit::Int(int) => int.suffix().is_empty() && int.base10_digits() == "0",
        Lit::Float(float) => {
            float.suffix().is_empty() && float.base10_parse::<f64>().is_ok_and(|x| x == 0.0)
        }
        _ => false,
    }
}

/// The quantity of `value` in `unit`, which is a type in scope where the macro is called.
fn measure(value: &Expr, unit: &Ident) -> TokenStream {
    quote!(::qalgebra::scalar::quantity::Q::new::<#unit>(#value))
}

/// The input of `qmatrix!`: its rows and its columns if they are given, then its entries.
pub enum Matrix {
    /// `1.0 meter, 0; 0, 4.0 meter`, a matrix of a single quantity, or `1.0, 0; x, 4.0`, one of
    /// ratios.
    Uniform(Vec<Vec<Entry>>),
    /// `(Length, Velocity), (Length, Velocity); 1.0, 0; 0, 1.0`, a matrix of different quantities.
    General {
        rows: Box<Type>,
        cols: Box<Type>,
        entries: Vec<Vec<Entry>>,
    },
}

/// Rows of entries: commas separate the entries of a row, and semicolons the rows, which all have
/// the same length.
fn parse_rows(input: ParseStream) -> Result<Vec<Vec<Entry>>> {
    let mut rows: Vec<Vec<Entry>> = Vec::new();
    while !input.is_empty() {
        let span = input.span();
        let row = Punctuated::<Entry, Token![,]>::parse_separated_nonempty(input)?;
        if rows.first().is_some_and(|first| first.len() != row.len()) {
            return Err(Error::new(span, "all rows must have the same length"));
        }
        rows.push(row.into_iter().collect());
        if !input.is_empty() {
            input.parse::<Token![;]>()?;
        }
    }
    if rows.is_empty() {
        return Err(Error::new(Span::call_site(), "expected some entries"));
    }
    Ok(rows)
}

/// Whether `ty` is an expression that also reads as a type, as `x` or `f(x)`: the names of values
/// start in lowercase, and those of types do not.
fn is_value(ty: &Type) -> bool {
    let Type::Path(path) = ty else { return false };
    let name = path.path.segments.last().map(|s| s.ident.to_string());
    name.is_some_and(|name| name.starts_with(|c: char| c.is_lowercase()))
}

impl Parse for Matrix {
    fn parse(input: ParseStream) -> Result<Self> {
        // Of a single quantity unless it starts with the rows and the columns, which are two types
        let fork = input.fork();
        let axes = (|| {
            let rows: Box<Type> = fork.parse()?;
            fork.parse::<Token![,]>()?;
            let cols: Box<Type> = fork.parse()?;
            fork.parse::<Token![;]>()?;
            Ok::<_, Error>((rows, cols))
        })();
        match axes {
            Ok((rows, cols)) if !is_value(&rows) && !is_value(&cols) => {
                input.advance_to(&fork);
                let entries = parse_rows(input)?;
                Ok(Self::General {
                    rows,
                    cols,
                    entries,
                })
            }
            _ => parse_rows(input).map(Self::Uniform),
        }
    }
}

impl Matrix {
    pub fn expand(&self) -> TokenStream {
        match self {
            Self::Uniform(rows) => expand_uniform(rows),
            Self::General {
                rows,
                cols,
                entries,
            } => expand_general(rows, cols, entries),
        }
    }
}

/// The values of entries of a single quantity, which their units tell and the zeros then take.
/// With no units, they are ratios.
fn uniform_values<'a>(entries: impl Iterator<Item = &'a Entry> + Clone) -> Vec<TokenStream> {
    let ratio = quote!(::qalgebra::si::ratio::Ratio);
    let has_units = entries
        .clone()
        .any(|entry| matches!(entry, Entry::Measure { .. }));

    let values = entries.map(|entry| match entry {
        Entry::Zero(_) if has_units => {
            quote!(::qalgebra::scalar::quantity::Q::<_, _>::ZERO)
        }
        Entry::Zero(_) => quote!(<#ratio>::ZERO),
        Entry::Measure { value, unit } => measure(value, unit),
        Entry::Value(value) if has_units => quote!(#value),
        Entry::Value(value) => quote!(::core::convert::Into::<#ratio>::into(#value)),
    });
    values.collect()
}

fn expand_uniform(rows: &[Vec<Entry>]) -> TokenStream {
    let values = uniform_values(rows.iter().flatten());
    let rows = values.chunks(rows[0].len()).map(|row| quote!([#(#row),*]));
    quote!(::qalgebra::geometry::matrix::QMatrix::from_rows([#(#rows),*]))
}

fn expand_general(rows: &Type, cols: &Type, entries: &[Vec<Entry>]) -> TokenStream {
    let (r, c) = (
        Literal::usize_unsuffixed(entries.len()),
        Literal::usize_unsuffixed(entries[0].len()),
    );
    // Not visible to the expressions of the entries
    let matrix = Ident::new("matrix", Span::mixed_site());
    let matrix = &matrix;
    let writes = entries.iter().enumerate().flat_map(|(i, row)| {
        row.iter().enumerate().filter_map(move |(j, entry)| {
            let (i, j) = (Literal::usize_unsuffixed(i), Literal::usize_unsuffixed(j));
            let value = match entry {
                Entry::Zero(_) => return None,
                Entry::Measure { value, unit } => measure(value, unit),
                // Lets a plain number stand for a dimensionless entry
                Entry::Value(value) => quote!(::core::convert::Into::into(#value)),
            };
            Some(quote!(#matrix.set::<#i, #j>(#value);))
        })
    });
    // In place, since moving the matrix for each entry is not always optimized out
    quote!({
        #[allow(unused_mut)]
        let mut #matrix = ::qalgebra::geometry::matrix::QMatrix::<#rows, #cols, #r, #c>::zeros();
        #(#writes)*
        #matrix
    })
}

/// The input of `qvector!` and `uvector!`: its entries, as `1.0 meter, 3.0 meter_per_second`.
pub struct Vector(Punctuated<Entry, Token![,]>);

impl Parse for Vector {
    fn parse(input: ParseStream) -> Result<Self> {
        if input.is_empty() {
            return Err(input.error("expected some entries"));
        }
        Punctuated::parse_terminated(input).map(Self)
    }
}

impl Vector {
    /// A `QVector` of the quantity of each entry.
    pub fn expand(&self) -> TokenStream {
        let values = self.0.iter().map(|entry| match entry {
            Entry::Zero(zero) => Error::new_spanned(
                zero,
                "the quantity of a vector's entry cannot be left out, write it as `0.0 meter`",
            )
            .to_compile_error(),
            Entry::Measure { value, unit } => measure(value, unit),
            Entry::Value(value) => quote!(#value),
        });
        quote!(::qalgebra::geometry::vector::QVector::from((#(#values,)*)))
    }

    /// A `UVector` of the single quantity of the entries.
    pub fn expand_uniform(&self) -> TokenStream {
        let values = uniform_values(self.0.iter());
        quote!(::qalgebra::geometry::vector::UVector::from([#(#values),*]))
    }
}
