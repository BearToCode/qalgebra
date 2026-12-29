use proc_macro2::{Literal, Span, TokenStream};
use quote::quote;
use syn::Ident;

/// The names of the quantities of a tuple of up to `max` of them.
fn names(max: usize) -> Vec<Ident> {
    (0..max)
        .map(|i| Ident::new(&format!("Q{i}"), Span::call_site()))
        .collect()
}

/// An implementation of `Append` for each pair of tuples of up to `max` quantities together.
pub fn tuple_appends(max: usize) -> TokenStream {
    let names = names(max);
    let pairs = (2..=max).flat_map(|size| (1..size).map(move |first| (size, first)));
    let impls = pairs.map(|(size, first)| {
        let all = &names[..size];
        let (head, tail) = all.split_at(first);
        let size = Literal::usize_unsuffixed(size);
        quote! {
            impl<#(#all),*> Append<(#(#tail,)*)> for (#(#head,)*) {
                type Vector = QVector<(#(#all,)*), #size>;
            }
        }
    });
    quote!(#(#impls)*)
}

/// An implementation of `Slice` for each start and length in each tuple of up to `max`
/// quantities.
pub fn tuple_slices(max: usize) -> TokenStream {
    let names = names(max);
    let slices = (1..=max).flat_map(|size| {
        (0..size).flat_map(move |start| (1..=size - start).map(move |len| (size, start, len)))
    });
    let impls = slices.map(|(size, start, len)| {
        let (all, taken) = (&names[..size], &names[start..start + len]);
        let (start, len) = (
            Literal::usize_unsuffixed(start),
            Literal::usize_unsuffixed(len),
        );
        quote! {
            impl<#(#all),*> Slice<#start, #len> for (#(#all,)*) {
                type Vector = QVector<(#(#taken,)*), #len>;
            }
        }
    });
    quote!(#(#impls)*)
}
