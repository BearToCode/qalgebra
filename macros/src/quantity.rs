use proc_macro2::{Literal, Span, TokenStream};
use quote::quote;
use syn::Ident;

/// The exponent `n` as a const argument, written as by hand: `-1`, not `{ -1 }`. rust-analyzer
/// does not evaluate a block, so with one, it would match no impl of the tables.
fn exponent(n: i8) -> TokenStream {
    let abs = Literal::u8_unsuffixed(n.unsigned_abs());
    if n < 0 { quote!(-#abs) } else { quote!(#abs) }
}

/// The tables of the exponents from `-max` to `max`, which those out of the range are left out of:
/// `ExpAdd` for their sums, `ExpMul` for their products, `ExpDiv` for their exact quotients by a
/// positive one, and `Node` for the node of each base unit they are the exponent of, or none for
/// zero. Then `Exponent` for the counts from 1 to 127, which are exponents of products.
pub fn exponent_tables(max: i8) -> TokenStream {
    let range = || -max..=max;
    let e = |n: i8| {
        let n = exponent(n);
        quote!(E<#n>)
    };
    let sums = range().flat_map(|a| range().map(move |b| (a, b)));
    let sums = sums.filter(|&(a, b)| (a + b).abs() <= max).map(|(a, b)| {
        let (a, b, sum) = (e(a), e(b), e(a + b));
        quote!(impl ExpAdd<#b> for #a { type Out = #sum; })
    });
    let products = range().flat_map(|a| range().map(move |n| (a, n)));
    let products = products.filter(|&(a, n)| (a as i32 * n as i32).abs() <= max as i32);
    let products = products.map(|(a, n)| {
        let (a, n, product) = (e(a), e(n), e(a * n));
        quote!(impl ExpMul<#n> for #a { type Out = #product; })
    });
    let quotients = range().flat_map(|a| (1..=max).map(move |n| (a, n)));
    let quotients = quotients.filter(|&(a, n)| a % n == 0).map(|(a, n)| {
        let (a, n, quotient) = (e(a), e(n), e(a / n));
        quote!(impl ExpDiv<#n> for #a { type Out = #quotient; })
    });
    let bases =
        ["m", "kg", "s", "A", "K", "mol", "cd"].map(|base| Ident::new(base, Span::call_site()));
    let nodes = range().filter(|&n| n != 0).map(|n| {
        let (exponent, n) = (e(n), exponent(n));
        quote!(impl Node for #exponent { #(type #bases<N> = #bases<#n, N>;)* })
    });
    let counts = (1..=i8::MAX).map(|n| {
        let (exponent, n) = (e(n), Literal::usize_unsuffixed(n as usize));
        quote!(impl Exponent for Count<#n> { type E = #exponent; })
    });
    quote! {
        #(#sums)*
        #(#products)*
        #(#quotients)*
        #(#nodes)*
        impl Node for E<0> { #(type #bases<N> = N;)* }
        #(#counts)*
    }
}
