use proc_macro::{Delimiter, TokenStream, TokenTree};

fn type_name_and_fields(input: TokenStream) -> (String, String, Vec<String>) {
    let mut tokens = input.into_iter().peekable();
    let mut label = None;
    let mut name = String::new();
    let mut fields = Vec::new();
    while let Some(token) = tokens.next() {
        match token {
            TokenTree::Punct(punct) if punct.as_char() == '#' => {
                if let Some(TokenTree::Group(group)) = tokens.next() {
                    let text = group.stream().to_string();
                    if let Some(rest) = text.strip_prefix("describe") {
                        label = rest.split('"').nth(1).map(str::to_string);
                    }
                }
            }
            TokenTree::Ident(ident) if ident.to_string() == "struct" || ident.to_string() == "enum" => {
                if let Some(TokenTree::Ident(type_name)) = tokens.next() {
                    name = type_name.to_string();
                }
            }
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace && !name.is_empty() => {
                let mut previous: Option<String> = None;
                for inner in group.stream() {
                    match inner {
                        TokenTree::Punct(punct) if punct.as_char() == ':' => {
                            if let Some(field) = previous.take() {
                                fields.push(field);
                            }
                        }
                        TokenTree::Ident(ident) => previous = Some(ident.to_string()),
                        TokenTree::Punct(punct) if punct.as_char() == ',' => previous = None,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    let label = label.unwrap_or_else(|| name.clone());
    (name, label, fields)
}

#[proc_macro_derive(Describe, attributes(describe))]
pub fn derive_describe(input: TokenStream) -> TokenStream {
    let (name, label, fields) = type_name_and_fields(input);
    let list = fields.iter().map(|field| format!("{field:?}")).collect::<Vec<_>>().join(", ");
    format!(
        "impl Describe for {name} {{
            fn describe() -> String {{
                format!(\"{{}} with fields [{{}}]\", {label:?}, [{list}].join(\", \"))
            }}
        }}"
    )
    .parse()
    .unwrap()
}

#[proc_macro]
pub fn square_table(input: TokenStream) -> TokenStream {
    let count: usize = input.to_string().trim().parse().unwrap();
    let values = (1..=count).map(|n| (n * n).to_string()).collect::<Vec<_>>().join(", ");
    format!("[{values}]").parse().unwrap()
}

#[proc_macro_attribute]
pub fn traced(attribute: TokenStream, item: TokenStream) -> TokenStream {
    let tag = attribute.to_string();
    let mut tokens: Vec<TokenTree> = item.into_iter().collect();
    let body = match tokens.pop() {
        Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => group.stream(),
        _ => panic!("traced expects a function"),
    };
    let head: TokenStream = tokens.into_iter().collect();
    format!("{head} {{ println!(\"enter {tag}\"); let result = {{ {body} }}; println!(\"leave {tag}\"); result }}")
        .parse()
        .unwrap()
}
