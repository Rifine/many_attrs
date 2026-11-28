#![doc = include_str!("../README.MD")]
#![deny(missing_docs)]

use proc_macro::TokenStream;
use quote::quote;
use syn::{Attribute, Ident, Item, Token, Visibility, parse::Parse, parse_macro_input};

#[doc = include_str!("../docs/share_attrs.md")]
#[proc_macro]
pub fn share_attrs(input: TokenStream) -> TokenStream {
    let ShareAttrsInput { items } = parse_macro_input!(input as ShareAttrsInput);

    quote! { #(#items)* }.into()
}

struct ShareAttrsInput {
    items: Vec<Item>,
}

impl Parse for ShareAttrsInput {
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
// Unsupported item kind: pass it through *without* merging
// attributes. We cannot emit a warning from a stable proc-macro
// (`proc_macro::Diagnostic` is nightly-only), so silence is the
// least-surprising choice — the user's code still compiles.
                unknown => unknown,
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

#[doc = include_str!("../docs/alias_attrs.md")]
#[proc_macro]
pub fn alias_attrs(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as AliasAttrsInput);

    let aliases = input.aliases.into_iter().map(|Alias { vis, attrs, name }| {
        
        let export = matches!(vis, Visibility::Public(_))
            .then(|| quote! { #[macro_export] });
        
        quote! {
            #export
            macro_rules! #name {
                ($($item:item)*) => {
                    $(
                        #(#attrs)*
                        $item
                    )
                }
            }
        }
    });

    quote! {
        #(#aliases)*
    }
    .into()
}

struct AliasAttrsInput {
    aliases: Vec<Alias>,
}

struct Alias {
    vis: Visibility,
    attrs: Vec<Attribute>,
    name: Ident,
}

impl Parse for AliasAttrsInput {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let mut aliases = Vec::new();

        while !input.is_empty() {
            aliases.push(Alias {
                vis: input.parse()?,
                attrs: input.call(Attribute::parse_outer)?,
                name: input.parse()?,
            });
            let _: Token![;] = input.parse()?;
        }

        Ok(Self { aliases })
    }
}
