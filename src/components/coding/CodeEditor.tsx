import { useEffect, useRef } from "preact/hooks";
import type { Theme } from "../../types";

interface CodeEditorProps {
  value: string;
  language: "python" | "javascript" | "rust";
  theme: Theme;
  onChange: (next: string) => void;
  onRunShortcut: () => void;
}

type EditorViewLike = {
  state: { doc: { toString: () => string } };
  dispatch: (tr: unknown) => void;
  destroy: () => void;
};

export function CodeEditor({
  value,
  language,
  theme,
  onChange,
  onRunShortcut,
}: CodeEditorProps) {
  const hostRef = useRef<HTMLDivElement | null>(null);
  const viewRef = useRef<EditorViewLike | null>(null);
  const onChangeRef = useRef(onChange);
  const onRunRef = useRef(onRunShortcut);

  onChangeRef.current = onChange;
  onRunRef.current = onRunShortcut;

  useEffect(() => {
    let cancelled = false;
    let instance: EditorViewLike | null = null;

    void (async () => {
      const [{ EditorView, basicSetup }, { keymap }] = await Promise.all([
        import("codemirror"),
        import("@codemirror/view"),
      ]);

      let langExt;
      if (language === "python") {
        const m = await import("@codemirror/lang-python");
        langExt = m.python();
      } else if (language === "javascript") {
        const m = await import("@codemirror/lang-javascript");
        langExt = m.javascript();
      } else {
        const m = await import("@codemirror/lang-rust");
        langExt = m.rust();
      }

      const extensions = [
        basicSetup,
        langExt,
        keymap.of([
          {
            key: "Mod-Enter",
            run: () => {
              onRunRef.current();
              return true;
            },
          },
        ]),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) {
            onChangeRef.current(update.state.doc.toString());
          }
        }),
        EditorView.theme({
          "&": {
            fontSize: "13px",
            height: "320px",
          },
          ".cm-scroller": {
            fontFamily: "var(--font-mono)",
            overflow: "auto",
          },
          ".cm-content": {
            padding: "10px 0",
          },
        }),
      ];

      if (theme === "dark") {
        const darkMod = await import("@codemirror/theme-one-dark");
        extensions.push(darkMod.oneDark);
      }

      if (cancelled || !hostRef.current) return;
      hostRef.current.replaceChildren();
      instance = new EditorView({
        doc: value,
        extensions,
        parent: hostRef.current,
      }) as unknown as EditorViewLike;
      viewRef.current = instance;
    })();

    return () => {
      cancelled = true;
      if (instance) {
        instance.destroy();
        viewRef.current = null;
      }
    };
  }, [language, theme]);

  useEffect(() => {
    const view = viewRef.current;
    if (!view) return;
    const current = view.state.doc.toString();
    if (current !== value) {
      view.dispatch({
        changes: { from: 0, to: current.length, insert: value },
      });
    }
  }, [value]);

  return <div ref={hostRef} class="cm-host" />;
}
