//! Proc macros for use when utilizing the `kwark` framework

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{Error, parse_macro_input, parse_quote, spanned::Spanned};

/// A proc macro to help build out the `State` type for the kwark editor
///
/// ```ignore
/// #[kwark::state]
/// struct MyState {}
///
/// #[kwark::state]
/// struct MyState2 {
///     // The plugin is created with `Default`
///     #[plugin]
///     my_plugin: PluginA,
///
///     // The plugin is created with the given expression
///     #[plugin(PluginB::new(4))]
///     other_plugin: PluginB,
///
///     // A field initialized with `Default`
///     counter: usize,
///
///     // A field with a default value from the given expression
///     #[init(4)]
///     tab_width: usize,
/// }
/// ```
#[proc_macro_attribute]
pub fn state(args: TokenStream, item: TokenStream) -> TokenStream {
    if !args.is_empty() {
        return quote! { compile_error!("`state` takes no arguments"); }.into();
    }
    let item = parse_macro_input!(item as syn::ItemStruct);
    expand_state(item)
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

fn expand_state(mut item: syn::ItemStruct) -> syn::Result<TokenStream2> {
    let name = item.ident.clone();
    let (impl_generics, ty_generics, where_clause) = item.generics.split_for_impl();
    let mut inits = Vec::new();
    let mut has_impls = Vec::new();

    for field in &mut item.fields {
        let Some(ident) = field.ident.clone() else {
            return Err(Error::new(
                field.span(),
                "state structs must have named fields",
            ));
        };

        let init = field
            .attrs
            .iter()
            .position(|a| a.path().is_ident("init"))
            .map(|pos| field.attrs.remove(pos));

        let Some(pos) = field.attrs.iter().position(|a| a.path().is_ident("plugin")) else {
            let value = if let Some(attr) = init {
                let expr: syn::Expr = attr.parse_args()?;
                quote! { #expr }
            } else {
                quote! { ::core::default::Default::default() }
            };

            inits.push(quote! { #ident: #value });
            continue;
        };
        if let Some(attr) = init {
            return Err(Error::new(
                attr.span(),
                "`#[init]` can't be used on a `#[plugin]` field",
            ));
        }
        // Strip the attribute, since rustc doesn't know it
        let attr = field.attrs.remove(pos);
        let plugin = field.ty.clone();

        let build = if let syn::Meta::Path(_) = &attr.meta {
            quote! { ::core::default::Default::default() }
        } else {
            let expr: syn::Expr = attr.parse_args()?;
            quote! { #expr }
        };

        inits.push(quote! {
            #ident: {
                let mut plugin: #plugin = #build;
                let state = ::kwark::plugin::Plugin::create_state(&mut plugin);
                ::kwark::plugin::Plugin::register(&mut plugin, cx);
                state
            }
        });

        field.ty = parse_quote!(<#plugin as ::kwark::plugin::Plugin>::State);

        has_impls.push(quote! {
            impl #impl_generics ::kwark::plugin::Has<#plugin> for #name #ty_generics #where_clause {
                fn retrieve(&self) -> &<#plugin as ::kwark::plugin::Plugin>::State {
                    &self.#ident
                }

                fn retrieve_mut(&mut self) -> &mut <#plugin as ::kwark::plugin::Plugin>::State {
                    &mut self.#ident
                }
            }
        });
    }

    // Avoids an unused variable warning when there are no plugins
    let cx = if has_impls.is_empty() {
        quote! { _ }
    } else {
        quote! { cx }
    };

    Ok(quote! {
        #item

        impl #impl_generics ::kwark::state::State for #name #ty_generics #where_clause {
            fn init(#cx: &mut ::kwark::Context) -> Self {
                Self { #(#inits),* }
            }
        }

        #(#has_impls)*
    })
}
