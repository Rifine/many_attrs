#![doc = include_str!("../README.MD")]
#![deny(missing_docs)]

use proc_macro::TokenStream;
use quote::quote;
use syn::{Attribute, Item, parse::Parse, parse_macro_input};

#[doc = include_str!("../docs/share_attrs.md")]
#[proc_macro]
pub fn share_attrs(input: TokenStream) -> TokenStream {
    let Input { items } = parse_macro_input!(input as Input);

    quote! { #(#items)* }.into()
}

struct Input {
    items: Vec<Item>,
}

impl Parse for Input {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let mut common_attrs: Vec<Attribute> = input.call(Attribute::parse_inner)?;

        common_attrs
            .iter_mut()
            .for_each(|attr| attr.style = syn::AttrStyle::Outer);

        let mut items = Vec::new();

        while !input.is_empty() {
            items.push(parse_item(input, &common_attrs)?);
        }

        Ok(Self { items })
    }
}

fn parse_item(input: syn::parse::ParseStream, common_attrs: &[Attribute]) -> syn::Result<Item> {
    let item = input.parse()?;

    macro_rules! item_arms {
        ($item:expr, $common_attrs:expr, $($variant:ident),* $(,)?) => {
            match $item {
                $(Item::$variant(mut item) => {
                    item.attrs = $common_attrs.iter().cloned().chain(item.attrs).collect();
                    Item::$variant(item)
                },)*
                unknown => return Err(syn::Error::new_spanned(
                    unknown,
                    "unsupported item kind",
                )),
            }
        };
    }

    let item = item_arms!(
        item,
        common_attrs,
        Enum,
        Fn,
        Impl,
        Mod,
        Static,
        Struct,
        Trait,
        TraitAlias,
        Type,
        Union,
        Use,
    );
    Ok(item)
}
