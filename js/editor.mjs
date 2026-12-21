import {parser as xmlParser} from "@lezer/xml";
import {classHighlighter, highlightCode} from "@lezer/highlight";
import {defaultKeymap, history, historyKeymap} from "@codemirror/commands";
import {acceptCompletion, autocompletion} from "@codemirror/autocomplete";
import {sbgnCompletion} from "./completion.mjs";
import {globalCompletion, localCompletionSource, python} from "@codemirror/lang-python";
import {bracketMatching, indentUnit, syntaxHighlighting} from "@codemirror/language";
import {EditorState} from "@codemirror/state";
import {EditorView, keymap, lineNumbers} from "@codemirror/view";

export function editor(parent, run, changed) {
  const extensions = [
    python(), syntaxHighlighting(classHighlighter), bracketMatching(), lineNumbers(),
    autocompletion({
      // A partially typed import is also a Python local. Prefer the actual
      // package members so Tab completes the name instead of inserting itself.
      override: [context => sbgnCompletion(context) ?? localCompletionSource(context), globalCompletion],
      interactionDelay: 0,
      icons: false,
    }),
    history(), indentUnit.of("    "), EditorView.lineWrapping,
    EditorView.contentAttributes.of({"aria-label": "Python code", spellcheck: "false"}),
    EditorView.updateListener.of(update => { if (update.docChanged) changed(); }),
    keymap.of([
      {key: "Tab", run: acceptCompletion},
      {key: "Mod-Enter", run: () => { run(); return true; }},
      ...defaultKeymap, ...historyKeymap,
    ]),
  ];
  const view = new EditorView({parent, extensions});
  return {
    load(doc) { view.setState(EditorState.create({doc, extensions})); },
    text() { return view.state.doc.toString(); },
    destroy() { view.destroy(); },
  };
}
function styled(parent, text, classes) {
  if (!classes) return parent.append(text);
  const span = document.createElement("span");
  span.className = classes;
  span.textContent = text;
  parent.append(span);
}

function highlight(parent, text, parser) {
  highlightCode(text, parser.parse(text), classHighlighter,
    (part, classes) => styled(parent, part, classes), () => parent.append("\n"));
}

// Keep the original file for download. Indent only the display, leaving
// mixed content and text values intact.
function indentXML(text) {
  const parts = [];
  let pos = 0, depth = 0;
  xmlParser.parse(text).iterate({
    enter({name, from, to, node}) {
      if (name !== "Element") return;
      const before = text.slice(pos, from).trimEnd();
      if (before) parts.push(before);
      parts.push("\n", "  ".repeat(depth));
      pos = from;
      const tag = node.getChild("OpenTag");
      if (!tag || !node.getChild("Element") || node.getChildren("Text").some(
        child => text.slice(child.from, child.to).trim()
      )) {
        parts.push(text.slice(from, to));
        pos = to;
        return false;
      }
      depth++;
    },
    leave({name, node}) {
      if (name !== "Element") return;
      depth--;
      const end = node.getChild("CloseTag");
      if (end) {
        parts.push(text.slice(pos, end.from).trimEnd(), "\n", "  ".repeat(depth));
        pos = end.from;
      }
    },
  });
  return (parts.join("") + text.slice(pos)).trimStart();
}

export function showXML(parent, text) {
  if (text.length > 200000) {
    parent.textContent = text;
    return;
  }
  const output = document.createDocumentFragment();
  highlight(output, indentXML(text), xmlParser);
  parent.replaceChildren(output);
}
