//! Expansion of `axis!`.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{
    Error, LitInt, Result, Token, Type,
    parse::{Parse, ParseStream},
    spanned::Spanned,
};

/// The most quantities a tuple can have to be an axis.
const MAX_ENTRIES: usize = 26;

/// The input of `axis!`, as `Length: 3, Time: 1`: the quantity of each entry.
pub struct Runs(Vec<Type>);

impl Parse for Runs {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut entries = Vec::new();
        while !input.is_empty() {
            let quantity: Type = input.parse()?;
            let (count, span) = match input.parse::<Option<Token![:]>>()? {
                Some(_) => {
                    let count: LitInt = input.parse()?;
                    (count.base10_parse::<usize>()?, count.span())
                }
                None => (1, quantity.span()),
            };
            if count > MAX_ENTRIES - entries.len() {
                let message = format!("an axis has {MAX_ENTRIES} quantities at most");
                return Err(Error::new(span, message));
            }
            entries.extend(std::iter::repeat_n(quantity, count));
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        if entries.is_empty() {
            return Err(input.error("expected the quantities, as `Length: 3, Time: 1`"));
        }
        Ok(Self(entries))
    }
}

impl Runs {
    pub fn expand(&self) -> TokenStream {
        let entries = &self.0;
        quote!((#(#entries,)*))
    }
}
