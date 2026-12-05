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
    let body = match &input.data {
        Data::Struct(s) => body(&ident.to_string(), &s.fields),
        _ => quote! { compile_error!("Observable : seules les structs sont supportées") },
    };
    let tokens = quote! {
        impl #imp ::playbench::observe::Observable for #ident #ty #wh {
            fn observe(&self, world: &::bevy::prelude::World) -> String { #body }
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
