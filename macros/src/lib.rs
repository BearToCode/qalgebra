mod quantities;

use proc_macro::TokenStream;

/// Implements the arithmetic of the exponents of the base units from `-max` to `max`,
/// as the types `E<N>`: their sums and products, their exact quotients, and the nodes
/// they make in the dimension of a quantity.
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

    quantities::exponent_tables(MAX).into()
}
