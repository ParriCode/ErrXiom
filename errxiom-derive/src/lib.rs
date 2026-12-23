//! Procedural macros for ErrXiom.

use proc_macro::TokenStream;
use quote::quote;
use syn::{Attribute, Data, DeriveInput, Fields, LitInt, LitStr, parse::Parse, parse_macro_input};

use proc_macro2::TokenStream as Tokens;
use std::collections::HashSet;

#[derive(Default)]
struct MatchArms {
    codes: Tokens,
    failures: Tokens,
    reasons: Tokens,
    solutions: Tokens,
    details: Tokens,
    reports: Tokens,
}

/// Derive diagnostics for an enum with an optional category and optional numeric codes.
/// A coded unit variant with a category also defines a typed constant
/// such as `Self::MATH_001`. The category must form a Rust identifier prefix.
/// Optional failure, reason, solution and details templates accept named fields
/// (`{name}`) and tuple positions (`{0}`) implementing Display. Double braces
/// escape literal braces. Use `#[diagnose(transparent)]` on a single-field
/// variant to forward all accessors and the full report to its inner error.
/// On an enum, transparency applies to variants without a code or message.
/// Only reference values safe for public display.
#[proc_macro_derive(
    Diagnose,
    attributes(category, code, failure, reason, solution, details, diagnose)
)]
pub fn derive_diagnose(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn attribute<T: Parse>(attrs: &[Attribute], name: &str) -> syn::Result<Option<T>> {
    let mut matches = attrs.iter().filter(|attr| attr.path().is_ident(name));
    let value = matches.next();
    if let Some(duplicate) = matches.next() {
        return Err(syn::Error::new_spanned(
            duplicate,
            format!("Duplicate #[{name}] attribute"),
        ));
    }
    value.map(Attribute::parse_args).transpose()
}

// Resolve placeholders during expansion. Generate positional arguments so
// format! cannot accidentally capture variables from the caller's scope.
fn message_arm(
    variant: &syn::Variant,
    pattern: &proc_macro2::TokenStream,
    name: &str,
) -> syn::Result<proc_macro2::TokenStream> {
    let Some(text) = attribute::<LitStr>(&variant.attrs, name)? else {
        return Ok(quote!(#pattern => ::core::option::Option::None,));
    };
    let template = text.value();
    if template.trim().is_empty() {
        return Err(syn::Error::new_spanned(
            &text,
            format!("#[{name}] message cannot be empty"),
        ));
    }
    let mut chars = template.chars().peekable();
    let mut format = String::new();
    let mut bindings = std::collections::BTreeMap::new();
    let mut args = Vec::new();

    while let Some(ch) = chars.next() {
        match ch {
            '{' | '}' if chars.next_if_eq(&ch).is_some() => {
                format.push(ch);
                format.push(ch);
            }
            '{' => {
                let key: String = std::iter::from_fn(|| chars.next_if(|c| *c != '}')).collect();
                if chars.next().is_none() {
                    return Err(syn::Error::new_spanned(&text, "Unclosed placeholder"));
                }
                if key.trim().is_empty() {
                    return Err(syn::Error::new_spanned(
                        &text,
                        "Expected a field name or tuple index inside braces",
                    ));
                }
                if key.contains(':') {
                    return Err(syn::Error::new_spanned(
                        &text,
                        "Format specifiers are unsupported. Use a field name or tuple index",
                    ));
                }
                if let Fields::Unnamed(fields) = &variant.fields
                    && key
                        .parse::<usize>()
                        .is_ok_and(|i| i >= fields.unnamed.len())
                {
                    return Err(syn::Error::new_spanned(
                        &text,
                        format!(
                            "Tuple index {key} out of range for {} (field count: {})",
                            variant.ident,
                            fields.unnamed.len()
                        ),
                    ));
                }
                let index = variant
                    .fields
                    .iter()
                    .enumerate()
                    .find_map(|(i, field)| {
                        let matches = match &field.ident {
                            Some(ident) => ident == key.as_str(),
                            None => i.to_string() == key,
                        };
                        matches.then_some(i)
                    })
                    .ok_or_else(|| {
                        syn::Error::new_spanned(
                            &text,
                            format!("Unknown field '{{{key}}}' on {}", variant.ident),
                        )
                    })?;

                let binding = bindings
                    .entry(index)
                    .or_insert_with(|| quote::format_ident!("__errxiom_{index}"));
                args.push(binding.clone());
                format.push_str("{}");
            }
            '}' => return Err(syn::Error::new_spanned(&text, "Escape a literal } with }}")),
            _ => format.push(ch),
        }
    }

    if args.is_empty() {
        let literal = LitStr::new(&format.replace("{{", "{").replace("}}", "}"), text.span());
        return Ok(
            quote!(#pattern => ::core::option::Option::Some(::std::borrow::Cow::Borrowed(#literal)),),
        );
    }

    // Bind each requested field once, even when its value is used repeatedly.
    let fields = variant.fields.iter().enumerate().filter_map(|(i, field)| {
        let binding = bindings.get(&i)?;
        let member = field.ident.as_ref().map_or_else(
            || {
                let index = syn::Index::from(i);
                quote!(#index)
            },
            |ident| quote!(#ident),
        );
        Some(quote!(#member: #binding))
    });
    let ident = &variant.ident;
    let format = LitStr::new(&format, text.span());
    Ok(quote! {
        Self::#ident { #(#fields,)* .. } => ::core::option::Option::Some(
            ::std::borrow::Cow::Owned(::std::format!(#format, #(#args),*))
        ),
    })
}
fn transparent(attrs: &[Attribute]) -> syn::Result<bool> {
    match attribute::<syn::Ident>(attrs, "diagnose")? {
        None => Ok(false),
        Some(mode) if mode == "transparent" => Ok(true),
        Some(mode) => Err(syn::Error::new_spanned(
            mode,
            "Expected #[diagnose(transparent)]",
        )),
    }
}

fn validate_placement<'a>(
    input: &DeriveInput,
    data: &'a syn::DataEnum,
) -> syn::Result<HashSet<&'a syn::Ident>> {
    let mut errors: Option<syn::Error> = None;
    let mut check = |attrs: &[Attribute], location: &str| {
        for attr in attrs {
            let Some(name) = attr.path().get_ident() else {
                continue;
            };
            let expected = match name.to_string().as_str() {
                "category" => "enum",
                "code" | "failure" | "reason" | "solution" | "details" => "variant",
                "diagnose" if matches!(location, "enum" | "variant") => continue,
                "diagnose" => "enum or variant",
                _ => continue,
            };
            if location != expected {
                let error = syn::Error::new_spanned(
                    attr,
                    format!("Place #[{name}] on the {expected}, not on the {location}"),
                );
                match &mut errors {
                    Some(errors) => errors.combine(error),
                    None => errors = Some(error),
                }
            }
        }
    };
    check(&input.attrs, "enum");
    for param in &input.generics.params {
        let attrs = match param {
            syn::GenericParam::Type(p) => &p.attrs,
            syn::GenericParam::Lifetime(p) => &p.attrs,
            syn::GenericParam::Const(p) => &p.attrs,
        };
        check(attrs, "generic parameter");
    }
    let mut names = HashSet::with_capacity(data.variants.len());
    for variant in &data.variants {
        names.insert(&variant.ident);
        check(&variant.attrs, "variant");
        for field in &variant.fields {
            check(&field.attrs, "field");
        }
    }
    errors.map_or(Ok(names), Err)
}

fn expand(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;

    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(name, "Diagnose requires an enum"));
    };
    let variant_names = validate_placement(input, data)?;
    if data.variants.is_empty() {
        return Err(syn::Error::new_spanned(
            name,
            "Diagnose requires at least one variant",
        ));
    }

    let category_literal = attribute::<LitStr>(&input.attrs, "category")?;

    let transparent_default = transparent(&input.attrs)?;
    let mut ids = HashSet::new();
    let mut constants = Tokens::new();
    let mut arms = MatchArms::default();
    let mut has_local = false;
    let category = match &category_literal {
        Some(text) if text.value().trim().is_empty() => {
            return Err(syn::Error::new_spanned(text, "Category cannot be empty"));
        }
        Some(text) if text.value().chars().any(char::is_control) => {
            return Err(syn::Error::new_spanned(
                text,
                "Category cannot contain control characters",
            ));
        }
        Some(text) => quote!(::core::option::Option::Some(#text)),
        None => quote!(::core::option::Option::None),
    };

    // Resolve the dependency name in the consumer's manifest, including aliases.
    let runtime = match proc_macro_crate::crate_name("errxiom")
        .map_err(|error| syn::Error::new_spanned(name, error))?
    {
        proc_macro_crate::FoundCrate::Itself => quote!(::errxiom),
        proc_macro_crate::FoundCrate::Name(alias) => {
            let ident = quote::format_ident!("{}", alias);
            quote!(::#ident)
        }
    };

    for variant in &data.variants {
        let ident = &variant.ident;
        let attrs = &variant.attrs;

        let explicit = transparent(attrs)?;
        let local = attrs.iter().find(|attr| {
            ["code", "failure", "reason", "solution", "details"]
                .iter()
                .any(|key| attr.path().is_ident(key))
        });
        if explicit && let Some(attr) = attrs.iter().find(|attr| attr.path().is_ident("code")) {
            return Err(syn::Error::new_spanned(
                attr,
                "Transparent variants cannot override the error code",
            ));
        }
        if explicit || (transparent_default && local.is_none()) {
            let mut fields = variant.fields.iter();
            let (Some(field), None) = (fields.next(), fields.next()) else {
                return Err(syn::Error::new_spanned(
                    ident,
                    "Transparent variants require exactly one field",
                ));
            };
            let pattern = match &field.ident {
                Some(name) => quote!(Self::#ident { #name: __errxiom_inner }),
                None => quote!(Self::#ident(__errxiom_inner)),
            };
            let forward = |method: &str| {
                let method = quote::format_ident!("{}", method);
                quote!(#pattern => #runtime::Diagnose::#method(__errxiom_inner),)
            };
            arms.codes.extend(forward("code"));
            let mut overrides = Tokens::new();
            let mut action = quote!(__errxiom_action);
            for (name, output) in [
                ("failure", &mut arms.failures),
                ("reason", &mut arms.reasons),
                ("solution", &mut arms.solutions),
                ("details", &mut arms.details),
            ] {
                if attrs.iter().any(|attr| attr.path().is_ident(name)) {
                    output.extend(message_arm(variant, &pattern, name)?);
                    if name == "failure" {
                        action =
                            quote!(__errxiom_action.or_else(|| #runtime::Diagnose::failure(self)));
                        continue;
                    }
                    let method = quote::format_ident!("{}", name);
                    overrides.extend(quote! {
                        if let ::core::option::Option::Some(message) = #runtime::Diagnose::#method(self) {
                            report = report.#method(message);
                        }
                    });
                } else if name == "details" {
                    output.extend(quote!(#pattern => #runtime::Diagnose::details(__errxiom_inner).map(::std::borrow::Cow::Owned),));
                } else {
                    output.extend(forward(name));
                }
            }
            if overrides.is_empty() {
                arms.reports.extend(quote!(#pattern => #runtime::Diagnose::diagnose_with(__errxiom_inner, #action),));
            } else {
                arms.reports.extend(quote!(#pattern => {
                    let mut report = #runtime::Diagnose::diagnose_with(__errxiom_inner, #action);
                    #overrides
                    report
                },));
            }
            continue;
        }

        has_local = true;
        let id = if let Some(code) = attribute::<LitInt>(attrs, "code")? {
            let value = code.base10_parse::<u16>()?;
            if !ids.insert(value) {
                return Err(syn::Error::new_spanned(
                    code,
                    format!("Duplicate code {value} in {name}"),
                ));
            }
            if let (Some(prefix), Fields::Unit) = (&category_literal, &variant.fields) {
                let key = format!("{}_{value:03}", prefix.value());
                let constant = syn::parse_str::<syn::Ident>(&key)
                    .ok()
                    .filter(|ident| ident == key.as_str() && !key.starts_with("r#"))
                    .ok_or_else(|| {
                        syn::Error::new_spanned(
                            prefix,
                            "Category must form a valid Rust constant name",
                        )
                    })?;
                if variant_names.contains(&constant) {
                    return Err(syn::Error::new_spanned(
                        code,
                        format!("Constant {constant} conflicts with a variant"),
                    ));
                }
                let doc = format!("Alias for [`Self::{ident}`].");
                constants.extend(quote! {
                    #[doc = #doc]
                    #[allow(non_upper_case_globals)]
                    pub const #constant: Self = Self::#ident;
                });
            }
            quote!(::core::option::Option::Some(#value))
        } else {
            quote!(::core::option::Option::None)
        };

        // Match the variant without reading potentially sensitive payloads.
        let pattern = match &variant.fields {
            Fields::Unit => quote!(Self::#ident),
            Fields::Unnamed(_) => quote!(Self::#ident(..)),
            Fields::Named(_) => quote!(Self::#ident { .. }),
        };
        arms.codes.extend(quote! {
            #pattern => &#runtime::ErrorCode { category: #category, id: #id },
        });
        arms.failures
            .extend(message_arm(variant, &pattern, "failure")?);
        arms.reasons
            .extend(message_arm(variant, &pattern, "reason")?);
        arms.solutions
            .extend(message_arm(variant, &pattern, "solution")?);
        arms.details
            .extend(message_arm(variant, &pattern, "details")?);
    }

    let MatchArms {
        codes,
        failures,
        reasons,
        solutions,
        details,
        mut reports,
    } = arms;
    if has_local {
        reports.extend(quote!(_ => {
            let mut report = #runtime::Diagnosis::default();
            report.code = #runtime::Diagnose::code(self);
            report.failure = __errxiom_action.or_else(|| #runtime::Diagnose::failure(self));
            report.reason = #runtime::Diagnose::reason(self);
            report.solution = #runtime::Diagnose::solution(self);
            if let ::core::option::Option::Some(message) = #runtime::Diagnose::details(self) {
                report = report.details(message);
            }
            report
        }));
    }

    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let catalog = (!constants.is_empty()).then(|| {
        quote! {
            impl #impl_generics #name #ty_generics #where_clause {
                #constants
            }
        }
    });
    Ok(quote! {
        #catalog
        impl #impl_generics #runtime::Diagnose for #name #ty_generics #where_clause {
            fn code(&self) -> &'static #runtime::ErrorCode {
                match self { #codes }
            }

            fn failure(&self) -> ::core::option::Option<::std::borrow::Cow<'static, str>> {
                match self { #failures }
            }

            fn reason(&self) -> ::core::option::Option<::std::borrow::Cow<'static, str>> {
                match self { #reasons }
            }

            fn solution(&self) -> ::core::option::Option<::std::borrow::Cow<'static, str>> {
                match self { #solutions }
            }

            fn details(&self) -> ::core::option::Option<::std::string::String> {
                let text: ::core::option::Option<::std::borrow::Cow<'static, str>> =
                    match self { #details };
                text.map(::std::borrow::Cow::into_owned)
            }

            fn diagnose(&self) -> #runtime::Diagnosis {
                #runtime::Diagnose::diagnose_with(self, ::core::option::Option::None)
            }

            fn diagnose_with(&self, __errxiom_action: ::core::option::Option<::std::borrow::Cow<'static, str>>) -> #runtime::Diagnosis {
                match self { #reports }
            }
        }
    })
}
