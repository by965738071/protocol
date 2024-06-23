use proc_macro::TokenStream;

use crate::mapstruct::map_struct;

mod optional;
mod mapstruct;

#[proc_macro_derive(Optional, attributes(optional))]
pub fn optional(input: TokenStream) -> TokenStream {
    optional::optional(input)
}


#[proc_macro_attribute]
pub fn mapStruct(arg: TokenStream, input: TokenStream) -> TokenStream {
    map_struct(arg, input)
}