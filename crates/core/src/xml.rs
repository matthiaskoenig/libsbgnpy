//! XML boundary. No DTD resolution, file access or network callbacks.
use crate::{RENDER_NAMESPACE, SBGN_NAMESPACE, sbgn_namespace};
use quick_xml::{Reader, events::Event};
use roxmltree::{Document, Node};

const EML: &str = "http://projects.eml.org/bcb/sbml/render/level2";

pub fn decode(bytes: &[u8]) -> Result<String, String> {
    use encoding_rs::{Encoding, UTF_8, UTF_16BE, UTF_16LE};
    let encoding = if let Some((enc, _)) = Encoding::for_bom(bytes) {
        enc
    } else if bytes.starts_with(b"\0<\0?") {
        UTF_16BE
    } else if bytes.starts_with(b"<\0?\0") {
        UTF_16LE
    } else if let Ok(Event::Decl(decl)) = Reader::from_reader(bytes).read_event()
        && let Some(enc) = decl.encoding()
    {
        let name = enc.map_err(|e| e.to_string())?;
        Encoding::for_label(&name).ok_or("Unsupported XML encoding")?
    } else {
        UTF_8
    };
    let (text, _, errors) = encoding.decode(bytes);
    if errors {
        return Err(format!("Invalid {} data", encoding.name()));
    }
    Ok(text.into_owned())
}

pub(crate) fn parse(xml: &str) -> Result<Document<'_>, String> {
    let doc = Document::parse(xml).map_err(|e| e.to_string())?;
    // Bound recursion before building the typed object tree, also on the WASM stack.
    if doc.descendants().any(|n| n.ancestors().nth(64).is_some()) {
        return Err("XML nesting exceeds 64 levels".into());
    }
    Ok(doc)
}

pub(crate) fn is_render(n: Node<'_, '_>) -> bool {
    matches!(n.tag_name().namespace(), Some(RENDER_NAMESPACE | EML))
}
pub(crate) fn compatible(a: Node<'_, '_>, b: Node<'_, '_>) -> bool {
    (sbgn_namespace(a.tag_name().namespace()) && sbgn_namespace(b.tag_name().namespace()))
        || (is_render(a) && is_render(b))
}

pub(crate) fn attribute_value<'a>(node: Node<'a, '_>, name: &str) -> Option<&'a str> {
    node.attribute(name).or_else(|| {
        if is_render(node) {
            node.attribute((node.tag_name().namespace()?, name))
        } else {
            None
        }
    })
}

pub(crate) fn attribute(out: &mut String, key: &str, value: &str, render: bool) {
    out.push(' ');
    if render {
        out.push_str("render:");
    }
    out.push_str(key);
    out.push_str("=\"");
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' => out.push_str("&#9;"),
            '\r' => out.push_str("&#13;"),
            '\n' => out.push_str("&#10;"),
            _ => out.push(c),
        }
    }
    out.push('"');
}

// Preserve mixed content, CDATA, prefixes and comments byte-for-byte. Supply
// namespace bindings inherited from ancestors outside the captured fragment.
pub(crate) fn fragment(node: Node<'_, '_>) -> String {
    let source = &node.document().input_text()[node.range()];
    let mut reader = Reader::from_str(source);
    let Ok(Event::Start(start) | Event::Empty(start)) = reader.read_event() else {
        return source.into();
    };
    let split = 1 + start.name().as_ref().len();
    let mut output = String::from(&source[..split]);
    let declared = |name: &str| {
        start
            .attributes()
            .flatten()
            .any(|a| a.key.as_ref() == name.as_bytes())
    };
    for ns in node.namespaces() {
        let key = ns
            .name()
            .map_or_else(|| "xmlns".into(), |p| format!("xmlns:{p}"));
        if !declared(&key) {
            attribute(&mut output, &key, ns.uri(), false);
        }
    }
    if node.default_namespace().is_none() && !declared("xmlns") {
        attribute(&mut output, "xmlns", "", false);
    }
    output.push_str(&source[split..]);
    output
}

/// Change namespace declarations only. Keep prefixes, text and attribute values.
pub fn upconvert(xml: &str) -> Result<String, String> {
    let doc = parse(xml)?;
    let source = &xml[doc.root_element().range()];
    let mut reader = Reader::from_str(source);
    let mut writer = quick_xml::Writer::new(Vec::new());
    loop {
        let mut event = reader.read_event().map_err(|e| e.to_string())?;
        match &mut event {
            Event::Eof => break,
            Event::Start(start) | Event::Empty(start) => {
                let old = start.clone();
                start.clear_attributes();
                for a in old.attributes() {
                    let mut a = a.map_err(|e| e.to_string())?;
                    let key = a.key.as_ref();
                    if (key == b"xmlns" || key.starts_with(b"xmlns:"))
                        && sbgn_namespace(std::str::from_utf8(&a.value).ok())
                    {
                        a.value = SBGN_NAMESPACE.as_bytes().into();
                    }
                    start.push_attribute(a);
                }
            }
            _ => {}
        }
        writer.write_event(event).map_err(|e| e.to_string())?;
    }
    String::from_utf8(writer.into_inner()).map_err(|e| e.to_string())
}

/// Reject unknown attributes instead of silently losing user data on export.
pub(crate) fn check_attributes(node: Node<'_, '_>, allowed: &[&str]) -> Result<(), String> {
    for attr in node.attributes() {
        let name = attr.name();
        if attr.namespace() == Some("http://www.w3.org/2001/XMLSchema-instance")
            && matches!(name, "schemaLocation" | "noNamespaceSchemaLocation")
        {
            continue;
        }
        if node.tag_name().namespace() == Some(EML)
            && node.has_tag_name("linearGradient")
            && matches!(name, "z1" | "z2" | "spreadMethod")
        {
            continue;
        }
        let qualified = is_render(node)
            && attr.namespace() == node.tag_name().namespace()
            && !node
                .attributes()
                .any(|a| a.name() == name && a.namespace().is_none());
        if !allowed.contains(&name) || (attr.namespace().is_some() && !qualified) {
            return Err(format!(
                "Unexpected attribute {name} on <{}>",
                node.tag_name().name()
            ));
        }
    }
    Ok(())
}
