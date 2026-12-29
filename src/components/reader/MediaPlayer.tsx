import { useEffect, useRef, useState } from "preact/hooks";
import { api } from "../../api/client";
import type { TranslationDict } from "../../i18n/en";
import { BookmarkIcon, RepeatIcon } from "../Icons";

interface MediaPlayerProps {
  dict: TranslationDict;
  assetId: number;
  assetType: "audio" | "video";
  title: string;
  initialStartMs?: number;
  onBookmark: (payload: {
    quote: string;
    locator: { start_ms: number; end_ms?: number };
    itemType: "listening" | "flashcard";
  }) => void;
}

function fmtTime(sec: number): string {
  const s = Math.max(0, Math.floor(sec));
  const m = Math.floor(s / 60);
  const rem = String(s % 60).padStart(2, "0");
  return `${m}:${rem}`;
}

export function MediaPlayer({
  dict,
  assetId,
  assetType,
  title,
  initialStartMs,
  onBookmark,
}: MediaPlayerProps) {
  const mediaRef = useRef<HTMLMediaElement | null>(null);
  const [speed, setSpeed] = useState(1);
  const [pointA, setPointA] = useState<number | null>(null);
  const [pointB, setPointB] = useState<number | null>(null);
  const [loopEnabled, setLoopEnabled] = useState(false);
  const [currentTime, setCurrentTime] = useState(0);

  const src = api.getMediaUrl(assetId);

  useEffect(() => {
    if (mediaRef.current) {
      mediaRef.current.playbackRate = speed;
    }
  }, [speed]);

  function handleLoadedMetadata() {
    const el = mediaRef.current;
    if (!el) return;
    el.playbackRate = speed;
    if (initialStartMs && initialStartMs > 0) {
      el.currentTime = initialStartMs / 1000;
    }
  }

  function handleTimeUpdate() {
    const el = mediaRef.current;
    if (!el) return;
    setCurrentTime(el.currentTime);
    if (
      loopEnabled &&
      pointA !== null &&
      pointB !== null &&
      pointB > pointA &&
      el.currentTime >= pointB
    ) {
      el.currentTime = pointA;
      void el.play().catch(() => {});
    }
  }

  function handleBookmark() {
    const el = mediaRef.current;
    const nowSec = el ? el.currentTime : currentTime;
    const startSec = pointA !== null && pointB !== null && pointB > pointA ? pointA : nowSec;
    const endSec = pointA !== null && pointB !== null && pointB > pointA ? pointB : undefined;
    const start_ms = Math.round(startSec * 1000);
    const end_ms = endSec !== undefined ? Math.round(endSec * 1000) : undefined;
    const label =
      endSec !== undefined
        ? `${title} [${fmtTime(startSec)} – ${fmtTime(endSec)}]`
        : `${title} [${fmtTime(startSec)}]`;

    onBookmark({
      quote: label,
      locator: end_ms !== undefined ? { start_ms, end_ms } : { start_ms },
      itemType: assetType === "audio" ? "listening" : "flashcard",
    });
  }

  return (
    <div class="stack-md">
      <div class="media-player-box">
        {assetType === "video" ? (
          <video
            ref={(el) => {
              mediaRef.current = el;
            }}
            src={src}
            controls
            preload="metadata"
            class="media-video"
            onLoadedMetadata={handleLoadedMetadata}
            onTimeUpdate={handleTimeUpdate}
          />
        ) : (
          <audio
            ref={(el) => {
              mediaRef.current = el;
            }}
            src={src}
            controls
            preload="metadata"
            style={{ width: "100%" }}
            onLoadedMetadata={handleLoadedMetadata}
            onTimeUpdate={handleTimeUpdate}
          />
        )}
      </div>

      <div class="reader-toolbar">
        <div class="row-wrap">
          <label class="field-help">{dict.reader.speedLabel}</label>
          {[0.75, 1, 1.25, 1.5].map((r) => (
            <button
              key={r}
              type="button"
              class={`pill tabular ${speed === r ? "active" : ""}`}
              style={{ padding: "4px 10px", fontSize: "12.5px" }}
              onClick={() => setSpeed(r)}
            >
              {r.toFixed(r === 1 ? 0 : 2)}x
            </button>
          ))}
        </div>

        <div class="row-wrap">
          <button
            type="button"
            class="btn btn-sm"
            onClick={() => setPointA(mediaRef.current?.currentTime ?? currentTime)}
          >
            {dict.reader.setA}{" "}
            <span class="mono">{pointA !== null ? fmtTime(pointA) : "—"}</span>
          </button>
          <button
            type="button"
            class="btn btn-sm"
            onClick={() => setPointB(mediaRef.current?.currentTime ?? currentTime)}
          >
            {dict.reader.setB}{" "}
            <span class="mono">{pointB !== null ? fmtTime(pointB) : "—"}</span>
          </button>
          <button
            type="button"
            class={`btn btn-sm ${loopEnabled ? "btn-primary" : ""}`}
            disabled={pointA === null || pointB === null || pointB <= pointA}
            onClick={() => setLoopEnabled((v) => !v)}
          >
            <RepeatIcon size={13} />
            {dict.reader.loopAB}
          </button>
          {(pointA !== null || pointB !== null) && (
            <button
              type="button"
              class="btn btn-sm btn-ghost"
              onClick={() => {
                setPointA(null);
                setPointB(null);
                setLoopEnabled(false);
              }}
            >
              {dict.reader.clearAB}
            </button>
          )}
        </div>
      </div>

      <div class="row-wrap" style={{ justifyContent: "space-between" }}>
        <span class="field-help tabular">
          Current: <strong class="mono">{fmtTime(currentTime)}</strong>
        </span>
        <button
          type="button"
          class="btn btn-primary btn-sm"
          onClick={handleBookmark}
        >
          <BookmarkIcon size={13} />
          {dict.reader.bookmarkBtn}
        </button>
      </div>
    </div>
  );
}
