mod axis;
mod matrix;
mod quantity;
mod tuple;

use proc_macro::TokenStream;

/// Implements the arithmetic of the exponents of the base units from `-max` to `max`,
/// as the types `E<N>`: their sums and products, their exact quotients, and the nodes
/// they make in the dimension of a quantity. Then the exponents of the counts from 1 to 127.
///
/// Used by [`qalgebra::base::dimension`].
///
/// `MAX` can be specified with the `QALGEBRA_MAX_EXPONENT` environment variable, 12 by default.
#[doc(hidden)]
#[proc_macro]
pub fn exponent_tables(_: TokenStream) -> TokenStream {
    const MAX: i8 = match option_env!("QALGEBRA_MAX_EXPONENT") {
        Some(s) => match usize::from_str_radix(s, 10) {
            Ok(n) => n as i8,
            Err(_) => panic!("QALGEBRA_MAX_EXPONENT must be an unsigned integer"),
        },
        None => 12, // default
    };

    quantity::exponent_tables(MAX).into()
}

/// Implements `Append` for each pair of tuples of up to this many quantities
/// together. The tuples have a maximum length which can be configured through
/// the `QALGEBRA_MAX_TUPLE_LENGTH` environmental variable, 12 by default.
#[doc(hidden)]
#[proc_macro]
pub fn tuple_appends(_: TokenStream) -> TokenStream {
    const MAX: usize = match option_env!("QALGEBRA_MAX_TUPLE_LENGTH") {
        Some(s) => match usize::from_str_radix(s, 10) {
            Ok(n) => n,
            Err(_) => panic!("QALGEBRA_MAX_TUPLE_LENGTH must be an unsigned integer"),
        },
        None => 12, // default
    };

    tuple::tuple_appends(MAX).into()
}

/// Implements `Slice` for each run of entries of the tuples of up to this
/// many quantities. The tuples have a maximum length which can be configured through
/// the `QALGEBRA_MAX_TUPLE_LENGTH` environmental variable, 12 by default.
#[doc(hidden)]
#[proc_macro]
pub fn tuple_slices(_: TokenStream) -> TokenStream {
    const MAX: usize = match option_env!("QALGEBRA_MAX_TUPLE_LENGTH") {
        Some(s) => match usize::from_str_radix(s, 10) {
            Ok(n) => n,
            Err(_) => panic!("QALGEBRA_MAX_TUPLE_LENGTH must be an unsigned integer"),
        },
        None => 12, // default
    };

    tuple::tuple_slices(MAX).into()
}

/// Builds a `QMatrix`, with the syntax of `nalgebra`'s `matrix!`: commas separate the entries of a
/// row, and semicolons the rows. The units are types, imported from the modules of `si`, as in
/// `q!`.
///
/// It builds a `Uniform` matrix from entries of a single quantity, where a `0` needs no unit:
/// ```ignore
/// use qalgebra::si::length::{kilometer, meter};
///
/// let a = qmatrix![1.0 meter, 0; 3.0 kilometer, 4.0 meter];
/// ```
/// With no units, it is a `Uniform` matrix of ratios, from plain numbers or `Ratio`s:
/// ```ignore
/// let a = qmatrix![1.0, 0; x, 4.0];
/// ```
/// Its first row cannot be just two constants, as in `qmatrix![A, B; 1.0, 2.0]`, which reads as
/// the rows and the columns below.
///
/// For a matrix of different quantities, first come its rows and columns, as in its type, then its
/// entries:
/// ```ignore
/// use qalgebra::si::{length::Length, time::second, velocity::Velocity};
///
/// let a = qmatrix![(Length, Length, Velocity), (Length, Velocity);
///     1.0, 0;
///     1.0, 2.0 second;
///     0,   1.0;
/// ];
/// ```
/// An entry of such a matrix is a value and its unit, `0` for a zero of any quantity, or an
/// expression of its quantity, where any other plain number stands for a dimensionless one.
#[proc_macro]
pub fn qmatrix(input: TokenStream) -> TokenStream {
    syn::parse_macro_input!(input as matrix::Matrix)
        .expand()
        .into()
}

/// Builds a `QVector` with the quantity of each entry, up to 26 of them. They are written as in
/// `qmatrix!`, except that a zero needs its unit too, as `0.0 meter`:
/// ```ignore
/// use qalgebra::si::{length::meter, velocity::meter_per_second};
///
/// // QVector<(Length, Velocity), 2>
/// let x = qvector![1.0 meter, 3.0 meter_per_second];
/// ```
/// For a vector of a single quantity, there is `uvector!`.
#[proc_macro]
pub fn qvector(input: TokenStream) -> TokenStream {
    syn::parse_macro_input!(input as matrix::Vector)
        .expand()
        .into()
}

/// Builds a `UVector`, of any number of entries of a single quantity, where a `0` needs no unit:
/// ```ignore
/// use qalgebra::si::length::{kilometer, meter};
///
/// // UVector<Length, 3>
/// let x = uvector![1.0 meter, 0, 2.0 kilometer];
/// ```
/// With no units, it is a vector of ratios, from plain numbers or `Ratio`s:
/// ```ignore
/// // UVector<Ratio, 3>
/// let x = uvector![1.0, 0, 0.5];
/// ```
#[proc_macro]
pub fn uvector(input: TokenStream) -> TokenStream {
    syn::parse_macro_input!(input as matrix::Vector)
        .expand_uniform()
        .into()
}

/// The axis of a `QVector` or a `QMatrix` made of runs of quantities, each written as the
/// quantity and the number of entries that have it, or the quantity alone for one entry: the
/// tuple of the quantities of the entries, up to 26 of them:
/// ```ignore
/// // QVector<(Length, Length, Length, Time), 4>
/// type State = QVector<axis![Length: 3, Time: 1], 4>;
/// type Transition = QMatrix<axis![Length: 3, Time], axis![Length: 3, Time], 4, 4>;
/// ```
/// For a single quantity of any length, there is `Same`, as in `UVector<Length, 20>`.
#[proc_macro]
pub fn axis(input: TokenStream) -> TokenStream {
    syn::parse_macro_input!(input as axis::Runs).expand().into()
}
