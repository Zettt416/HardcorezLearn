import { useEffect, useRef, useState } from "preact/hooks";
import { api } from "../../api/client";
import type { TranslationDict } from "../../i18n/en";
import { BookmarkIcon } from "../Icons";

interface PdfViewerProps {
  dict: TranslationDict;
  assetId: number;
  initialPage?: number;
  onHighlight: (payload: { quote: string; locator: { page: number } }) => void;
}

type PdfDocLike = {
  numPages: number;
  getPage: (n: number) => Promise<PdfPageLike>;
  destroy: () => Promise<void>;
};

type PdfPageLike = {
  getViewport: (opts: { scale: number }) => { width: number; height: number };
  render: (opts: {
    canvasContext: CanvasRenderingContext2D;
    viewport: { width: number; height: number };
    canvas?: HTMLCanvasElement;
  }) => { promise: Promise<void>; cancel: () => void };
  getTextContent: () => Promise<{
    items: Array<{ str?: string; transform?: number[]; height?: number }>;
  }>;
};

export function PdfViewer({
  dict,
  assetId,
  initialPage,
  onHighlight,
}: PdfViewerProps) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const textBoxRef = useRef<HTMLDivElement | null>(null);
  const [pdfDoc, setPdfDoc] = useState<PdfDocLike | null>(null);
  const [numPages, setNumPages] = useState(0);
  const [page, setPage] = useState(initialPage && initialPage > 0 ? initialPage : 1);
  const [zoom, setZoom] = useState(1.25);
  const [pageText, setPageText] = useState("");
  const [selectedQuote, setSelectedQuote] = useState("");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    let loadedDoc: PdfDocLike | null = null;

    setLoading(true);
    setError(null);
    void (async () => {
      try {
        const [pdfjs, workerMod, bytes] = await Promise.all([
          import("pdfjs-dist"),
          import("pdfjs-dist/build/pdf.worker.min.mjs?url"),
          api.readAssetBytes(assetId),
        ]);
        pdfjs.GlobalWorkerOptions.workerSrc = workerMod.default;
        const task = pdfjs.getDocument({ data: bytes });
        const doc = (await task.promise) as unknown as PdfDocLike;
        if (cancelled) {
          void doc.destroy();
          return;
        }
        loadedDoc = doc;
        setPdfDoc(doc);
        setNumPages(doc.numPages);
        const startPage =
          initialPage && initialPage >= 1 && initialPage <= doc.numPages
            ? initialPage
            : 1;
        setPage(startPage);
      } catch (e) {
        if (!cancelled) setError(String(e));
      } finally {
        if (!cancelled) setLoading(false);
      }
    })();

    return () => {
      cancelled = true;
      if (loadedDoc) void loadedDoc.destroy();
    };
  }, [assetId]);

  useEffect(() => {
    if (!pdfDoc || !canvasRef.current) return;
    let cancelled = false;
    let cancelRender: (() => void) | null = null;

    void (async () => {
      const pdfPage = await pdfDoc.getPage(page);
      if (cancelled || !canvasRef.current) return;

      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      const viewport = pdfPage.getViewport({ scale: zoom * dpr });
      const cssViewport = pdfPage.getViewport({ scale: zoom });
      const canvas = canvasRef.current;
      canvas.width = Math.floor(viewport.width);
      canvas.height = Math.floor(viewport.height);
      canvas.style.width = `${Math.floor(cssViewport.width)}px`;
      canvas.style.height = `${Math.floor(cssViewport.height)}px`;

      const ctx = canvas.getContext("2d");
      if (ctx) {
        const renderTask = pdfPage.render({
          canvasContext: ctx,
          viewport,
          canvas,
        });
        cancelRender = () => renderTask.cancel();
        try {
          await renderTask.promise;
        } catch {
          // cancelled render on fast page switch
        }
      }

      const content = await pdfPage.getTextContent();
      if (!cancelled) {
        const joined = content.items
          .map((it) => it.str ?? "")
          .join(" ")
          .replace(/\s+/g, " ")
          .trim();
        setPageText(joined);
        setSelectedQuote("");
      }
    })();

    return () => {
      cancelled = true;
      if (cancelRender) cancelRender();
    };
  }, [pdfDoc, page, zoom]);

  function captureTextSelection() {
    const sel = window.getSelection();
    if (!sel || sel.isCollapsed || !textBoxRef.current) {
      setSelectedQuote("");
      return;
    }
    const anchor = sel.anchorNode;
    if (!anchor || !textBoxRef.current.contains(anchor)) return;
    const text = sel.toString().trim();
    setSelectedQuote(text.length >= 3 ? text : "");
  }

  if (loading) {
    return <div class="sheet">{dict.common.loading}</div>;
  }
  if (error) {
    return (
      <div class="toast error">
        <span>{error}</span>
      </div>
    );
  }

  return (
    <div class="stack-sm">
      <div class="reader-toolbar">
        <div class="row-wrap">
          <button
            type="button"
            class="btn btn-sm"
            disabled={page <= 1}
            onClick={() => setPage((p) => Math.max(1, p - 1))}
          >
            {dict.reader.prevPage}
          </button>
          <span class="row-wrap tabular" style={{ fontSize: "13px" }}>
            {dict.reader.pageLabel}
            <input
              type="number"
              class="input tabular"
              style={{ width: "68px", padding: "4px 8px" }}
              min={1}
              max={numPages}
              value={page}
              onChange={(e) => {
                const v = Number((e.target as HTMLInputElement).value);
                if (Number.isFinite(v) && v >= 1 && v <= numPages) {
                  setPage(v);
                }
              }}
            />
            / {numPages}
          </span>
          <button
            type="button"
            class="btn btn-sm"
            disabled={page >= numPages}
            onClick={() => setPage((p) => Math.min(numPages, p + 1))}
          >
            {dict.reader.nextPage}
          </button>
        </div>

        <div class="row-wrap">
          <label class="field-help">{dict.reader.zoomLabel}</label>
          <select
            class="select tabular"
            style={{ width: "auto", padding: "4px 8px" }}
            value={zoom}
            onChange={(e) =>
              setZoom(Number((e.target as HTMLSelectElement).value))
            }
          >
            <option value={0.75}>75%</option>
            <option value={1}>100%</option>
            <option value={1.25}>125%</option>
            <option value={1.5}>150%</option>
            <option value={2}>200%</option>
          </select>
        </div>
      </div>

      <div class="pdf-canvas-wrap">
        <canvas ref={canvasRef} class="pdf-canvas" />
      </div>

      <div class="quote-box stack-sm">
        <div class="row-wrap" style={{ justifyContent: "space-between" }}>
          <span class="section-label" style={{ margin: 0 }}>
            Selectable Page Text (p. {page})
          </span>
          {selectedQuote && (
            <button
              type="button"
              class="btn btn-primary btn-sm"
              onClick={() => {
                onHighlight({ quote: selectedQuote, locator: { page } });
                window.getSelection()?.removeAllRanges();
                setSelectedQuote("");
              }}
            >
              <BookmarkIcon size={13} />
              {dict.reader.createFromSelection}
            </button>
          )}
        </div>
        <div
          ref={textBoxRef}
          class="quote-text"
          style={{ maxHeight: "180px", overflowY: "auto" }}
          onMouseUp={captureTextSelection}
          onKeyUp={captureTextSelection}
        >
          {pageText || "—"}
        </div>
      </div>
    </div>
  );
}
