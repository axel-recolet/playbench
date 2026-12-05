//! `#[derive(Observable)]` : génère un résumé texte lisible d'un composant.
//! Un champ marqué `#[observe(skip)]` est omis.

use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Field, Fields, parse_macro_input};

#[proc_macro_derive(Observable, attributes(observe))]
pub fn derive_observable(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let ident = &input.ident;
    let (imp, ty, wh) = input.generics.split_for_impl();
    let name = ident.to_string();
    let Data::Struct(s) = &input.data else {
        return quote! { compile_error!("Observable : seules les structs sont supportées"); }.into();
    };
    let text = body(&name, &s.fields);
    let dynamic = dynamic_body(&s.fields);
    let tokens = quote! {
        impl #imp ::playbench::observe::Observable for #ident #ty #wh {
            const NAME: &'static str = #name;
            fn observe(&self, world: &::bevy::prelude::World) -> String { #text }
            fn dynamic(&self, world: &::bevy::prelude::World) -> ::playbench::rhai::Dynamic { #dynamic }
        }
    };
    tokens.into()
}

fn skipped(f: &Field) -> bool {
    f.attrs.iter().any(|a| {
        a.path().is_ident("observe")
            && a.parse_args::<syn::Ident>().is_ok_and(|i| i == "skip")
    })
}

/// Corps de `observe` : `Nom`, `Nom{a=.. b=..}` ou `Nom(.. ..)`.
fn body(name: &str, fields: &Fields) -> proc_macro2::TokenStream {
    let value = quote! { ::playbench::observe::ObserveValue::value };
    let parts: Vec<_> = fields
        .iter()
        .enumerate()
        .filter(|(_, f)| !skipped(f))
        .map(|(i, f)| match &f.ident {
            Some(id) => {
                let label = format!("{id}=");
                quote! { format!("{}{}", #label, #value(&self.#id, world)) }
            }
            None => {
                let idx = syn::Index::from(i);
                quote! { #value(&self.#idx, world) }
            }
        })
        .collect();
    let (open, close) = match fields {
        Fields::Named(_) => ("{", "}"),
        Fields::Unnamed(_) => ("(", ")"),
        Fields::Unit => return quote! { #name.to_string() },
    };
    quote! {
        let parts: Vec<String> = vec![#(#parts),*];
        format!("{}{}{}{}", #name, #open, parts.join(" "), #close)
    }
}

/// Corps de `dynamic` : `true`, la valeur seule, un tableau ou une map.
fn dynamic_body(fields: &Fields) -> proc_macro2::TokenStream {
    let dynamic = quote! { ::playbench::observe::ObserveValue::dynamic };
    let kept: Vec<(usize, &Field)> = fields.iter().enumerate().filter(|(_, f)| !skipped(f)).collect();
    match fields {
        Fields::Unit => quote! { true.into() },
        Fields::Named(_) => {
            let entries = kept.iter().map(|(_, f)| {
                let id = f.ident.as_ref().expect("champ nommé");
                let key = id.to_string();
                quote! { (#key.into(), #dynamic(&self.#id, world)) }
            });
            quote! { ::playbench::rhai::Map::from([#(#entries),*]).into() }
        }
        Fields::Unnamed(_) => {
            let items: Vec<_> = kept
                .iter()
                .map(|(i, _)| {
                    let idx = syn::Index::from(*i);
                    quote! { #dynamic(&self.#idx, world) }
                })
                .collect();
            if items.len() == 1 {
                let one = &items[0];
                quote! { #one }
            } else {
                quote! { ::playbench::rhai::Array::from([#(#items),*]).into() }
            }
        }
    }
}
