use super::{access, column_ident, parsed_value, primary_key, relation::read_allowed};
use crate::CodegenError;
use crate::backend::{module_name, parse_ident};
use appstruct_ir::{AppIr, EntityIr, FieldTypeIr};
use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::LitStr;

pub(super) fn rules(
    ir: &AppIr,
    parent: &EntityIr,
    module: &syn::Ident,
    keys: &mut Vec<LitStr>,
) -> Result<Vec<TokenStream>, CodegenError> {
    let mut rules = Vec::new();
    let primary = column_ident(primary_key(parent)?)?;
    for child in &ir.entities {
        for field in child.fields.iter().filter(|field| {
            field.capabilities.filterable
                && matches!(&field.ty, FieldTypeIr::Relation { target } if target == &parent.id)
        }) {
            let child_module = parse_ident(&module_name(child))?;
            let policy = format_ident!("{}_policy", module_name(child));
            let foreign = column_ident(field)?;
            let readable = read_allowed(field);
            let scope = access::related_scope(child, &child_module, &child.access.list)?;
            let path = format!("related.{}.{}", child.rust_name, field.rust_name);
            let key = format!("filter[{path}]");
            let prefix = format!("filter[{path}.");
            keys.push(LitStr::new(&key, Span::call_site()));
            let mut conditions = Vec::new();
            for item in child
                .fields
                .iter()
                .filter(|item| item.capabilities.filterable)
            {
                let name = format!("{prefix}{}]", item.rust_name);
                keys.push(LitStr::new(&name, Span::call_site()));
                let allowed = read_allowed(item);
                let column = column_ident(item)?;
                let value = parsed_value(item, &quote!(raw));
                let exact = quote! { #child_module::Column::#column.eq(#value) };
                let predicate = if matches!(item.ty, FieldTypeIr::Datetime) {
                    quote! {
                        if raw == "last_168h" {
                            relation_select = relation_select.filter(#child_module::Column::#column.gte(request_time - chrono::Duration::hours(168)))
                                .filter(#child_module::Column::#column.lte(request_time));
                        } else { relation_select = relation_select.filter(#exact); }
                    }
                } else {
                    quote! { relation_select = relation_select.filter(#exact); }
                };
                conditions.push(quote! {
                    if let Some(raw) = query.filters.get(#name) {
                        if !(#allowed) { return Err(access_denied(context)); }
                        #predicate
                    }
                });
            }
            rules.push(quote! {
                if let Some(mode) = query.filters.get(#key) {
                    use crate::entities::#child_module;
                    if !(#readable) || !state.extensions.#policy().can_list(context).await? {
                        return Err(access_denied(context));
                    }
                    let mut relation_select = #child_module::select().select_only()
                        .column(#child_module::Column::#foreign)
                        .filter(#child_module::Column::#foreign.is_not_null());
                    #scope
                    #(#conditions)*
                    let subquery = relation_select.into_query();
                    select = select.filter(match mode.as_str() {
                        "exists" => #module::Column::#primary.in_subquery(subquery),
                        "none" => #module::Column::#primary.not_in_subquery(subquery),
                        _ => return Err(ApiError::InvalidQuery("expected exists or none".into())),
                    });
                } else if query.filters.keys().any(|name| name.starts_with(#prefix)) {
                    return Err(ApiError::InvalidQuery("missing relation mode".into()));
                }
            });
        }
    }
    Ok(rules)
}
