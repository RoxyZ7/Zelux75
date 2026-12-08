import { tx } from "@/lib/locale";
import { useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { toast } from "sonner";
import { open } from "@tauri-apps/plugin-dialog";
import { ArrowDown, ArrowLeft, ArrowRight, ArrowUp, HardDriveDownload, ImageIcon, Info, Loader2, Moon, Sparkles } from "lucide-react";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { Label } from "@/components/ui/label";
import { Slider } from "@/components/ui/slider";
import { Switch } from "@/components/ui/switch";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { Keyboard } from "@/components/keyboard";
import { MiniKeyboard } from "@/components/mini-keyboard";
import { blankFrame, FrameEditor } from "@/components/frame-editor";
import { PresetBar } from "@/components/preset-bar";
import { ColourList, ColourPresets, MAX_COLOURS } from "@/components/colour-list";
import { cn } from "@/lib/utils";
import { api, AnimDirection, AnimFrame, AnimKind, AnimSettings, AnimState, Catalog, ImageFit, ImageInfo, Presets, Rgb, Snapshot, toHex } from "@/lib/api";
import { friendly } from "@/lib/errors";

const KINDS: { id: AnimKind; label: string; help: string; soon?: boolean }[] = [
  { id: "stream", label: "Stream", help: "Your colours flow across the board" },
  { id: "breathing", label: "Breathing", help: "Fades in and out, a new colour each breath" },
  { id: "wave", label: "Wave", help: "A bright crest sweeps over your colours" },
  { id: "sparkle", label: "Sparkle", help: "Keys twinkle in your colours over a dim glow" },
  { id: "gradient", label: "Gradient", help: "Your colours spread across the board, still" },
  { id: "fire", label: "Fire", help: "Flames rise from one edge, in your colours" },
  { id: "aurora", label: "Aurora", help: "Slow curtains of light drift across the board" },
  { id: "ripple", label: "Ripple", help: "Drops land on keys and send rings outwards" },
  { id: "comet", label: "Comet", help: "A comet with a fading tail races around the edge" },
  { id: "custom", label: "Your own", help: "Frames you paint, each fading into the next" },
  { id: "image", label: "Image", help: "Plays a GIF or picture on the keys" },
];

const FITS: { id: ImageFit; label: string; help: string }[] = [
  { id: "fill", label: "Fill", help: "Covers the board; the edges may be cut off" },
  { id: "fit", label: "Fit", help: "Shows the whole picture; the rest stays dark" },
  { id: "stretch", label: "Stretch", help: "Squeezes the picture to the board's shape" },
];

/** The file name of a path, for showing which picture is chosen. */
const fileName = (path: string) => path.split(/[\\/]/).pop() ?? path;


const DIRECTIONS: { id: AnimDirection; icon: typeof ArrowRight }[] = [
  { id: "right", icon: ArrowRight },
  { id: "left", icon: ArrowLeft },
  { id: "up", icon: ArrowUp },
  { id: "down", icon: ArrowDown },
];

export function AnimationsPage({ catalog, onBoardChange }: { catalog: Catalog; onBoardChange?: (s: Snapshot) => void }) {
  const [state, setState] = useState<AnimState | null>(null);
  const [frame, setFrame] = useState<AnimFrame | null>(null);
  const [busy, setBusy] = useState(false);
  const [savingBoot, setSavingBoot] = useState(false);
  const [mine, setMine] = useState<Presets["animations"]>([]);
  const [ready, setReady] = useState<Presets["animations_ready"]>([]);
  const [importing, setImporting] = useState(false);
  const [info, setInfo] = useState<ImageInfo | null>(null);
  const [imageColors, setImageColors] = useState<Rgb[]>([]);
  // every kind drawn with your settings, for the cards and (while off) the big keyboard
  const [previews, setPreviews] = useState<[number, Rgb][][]>([]);
  const latest = useRef<AnimSettings | null>(null);
  const pending = useRef<number | null>(null);

  useEffect(() => {
    const t0 = performance.now();
    let busy = false;
    const timer = window.setInterval(() => {
      const settings = latest.current;
      if (!settings || busy || document.hidden) return;
      busy = true;
      api
        .animPreview(settings, KINDS.map((k) => k.id), (performance.now() - t0) / 1000)
        .then(setPreviews)
        .catch(() => {})
        .finally(() => (busy = false));
    }, 80);
    return () => window.clearInterval(timer);
  }, []);

  useEffect(() => {
    api.animGet().then(setState);
    api
      .presetsGet()
      .then((p) => {
        setMine(p.animations);
        setReady(p.animations_ready);
        const oldImagePresets = p.animations.filter((preset) => preset.settings.kind === "image" && preset.settings.image && !preset.swatch?.length);
        Promise.all(oldImagePresets.map(async (preset) => {
          try {
            const image = await api.animImageImport(preset.settings.image!);
            const saved = await api.animPresetSave(preset.name, preset.settings, image.colors);
            return saved.animations.find((item) => item.name === preset.name) ?? { ...preset, swatch: image.colors };
          } catch { return preset; }
        })).then((upgraded) => {
          if (upgraded.length) setMine((current) => current.map((preset) => upgraded.find((next) => next.name === preset.name) ?? preset));
        });
      })
      .catch(() => {});
    const offs = [
      listen<AnimFrame>("anim-frame", (e) => setFrame(e.payload)),
      listen<AnimState>("anim-state", (e) => {
        setState(e.payload);
        if (!e.payload.running) setFrame(null);
      }),
      listen<string>("anim-error", (e) => toast.error(tx("Animation"), { description: friendly(e.payload) })),
    ];
    return () => offs.forEach((p) => p.then((off) => off()));
  }, []);

  useEffect(() => {
    const settings = state?.settings;
    if (settings?.kind !== "image" || !settings.image || info?.path === settings.image) return;
    api.animImageImport(settings.image).then((image) => { setInfo(image); setImageColors(image.colors); }).catch(() => {});
  }, [state?.settings.kind, state?.settings.image, info?.path]);

  if (!state) return null;
  const s = state.settings;
  latest.current = s;

  /** Change settings: shown at once, saved and sent shortly after (sliders send many). */
  const set = (p: Partial<AnimSettings>) => {
    const next = { ...s, ...p };
    setState({ ...state, settings: next });
    if (pending.current) window.clearTimeout(pending.current);
    pending.current = window.setTimeout(() => api.animUpdate(next).catch(() => {}), 120);
  };

  const toggle = async (on: boolean) => {
    setBusy(true);
    try {
      setState(on ? await api.animStart(s) : await api.animStop());
      if (!on) setFrame(null);
    } catch (e) {
      toast.error(on ? tx("Can't start the animation") : tx("Can't stop the animation"), { description: friendly(e) });
    } finally {
      setBusy(false);
    }
  };

  const chooseImage = async () => {
    const path = await open({
      title: tx("Choose a GIF or picture"),
      filters: [{ name: tx("Images"), extensions: ["gif", "png", "jpg", "jpeg", "webp"] }],
    });
    if (typeof path !== "string") return;
    setImporting(true);
    try {
      const i = await api.animImageImport(path);
      setInfo(i);
      setImageColors(i.colors);
      set({ kind: "image", image: i.path });
    } catch (e) {
      toast.error(tx("Can't use that picture"), { description: friendly(e) });
    } finally {
      setImporting(false);
    }
  };

  // the keyboard's own frames while it runs, the preview while it's off
  const preview = previews[KINDS.findIndex((k) => k.id === s.kind)] ?? [];
  const colours = new Map<number, Rgb>(state.running ? (frame?.keys ?? []) : preview);
  const isImage = s.kind === "image";
  const isCustom = s.kind === "custom";

  /** Choosing an animation; your own starts with two frames in your first two colours. */
  const choose = (kind: AnimKind) => {
    if (kind === "fire" && s.kind !== "fire") return set({ kind, direction: "up" });
    if (kind === "custom" && s.frames.length === 0) {
      return set({ kind, frames: [blankFrame(s.colors[0] ?? [255, 0, 0]), blankFrame(s.colors[1] ?? [0, 0, 0])] });
    }
    set({ kind });
  };
  const usesDirection = ["stream", "wave", "gradient", "fire", "aurora"].includes(s.kind);

  const saveBootLighting = async () => {
    const bootColors: Rgb[] = Array.from({ length: 126 }, (_, i) => colours.get(i) ?? [0, 0, 0]);
    setSavingBoot(true);
    try {
      const snap = await api.setCustom(bootColors, !state.running);
      onBoardChange?.(snap);
      toast.success(tx("Saved to keyboard memory"), {
        description: tx("This static colour layout now turns on immediately when you power on your PC (before Windows starts)."),
      });
    } catch (e) {
      toast.error(tx("Can't save to keyboard"), { description: friendly(e) });
    } finally {
      setSavingBoot(false);
    }
  };

  return (
    <div className="grid gap-4">
      <div className="grid grid-cols-2 gap-2 sm:grid-cols-3 md:grid-cols-5">
        {KINDS.map((k, i) => (
          <button
            key={k.id}
            type="button"
            disabled={k.soon}
            title={tx(k.help)}
            onClick={() => choose(k.id)}
            className={cn(
              "bg-card hover:border-primary/50 grid gap-1.5 rounded-lg border p-2 text-left transition-colors disabled:opacity-50",
              s.kind === k.id && "border-primary ring-primary/30 ring-2",
            )}
          >
            <MiniKeyboard keys={catalog.keys} colours={new Map(previews[i] ?? [])} className="w-full" />
            <span className="flex items-center gap-1.5 text-sm font-medium">
              {tx(k.label)}
              {k.soon && (
                <Badge variant="outline" className="text-[10px]">
                  {tx("Soon")} </Badge>
              )}
            </span>
          </button>
        ))}
      </div>

      <div className="grid gap-4">
        <Card>
          <CardHeader className="flex flex-row items-start justify-between gap-4">
            <div className="grid gap-1.5">
              <CardTitle className="flex items-center gap-2">
                <Sparkles className="size-5" /> {isImage ? tx("Your picture, on the keys") : tx("Your colours, animated")}
                {!state.running && (
                  <Badge variant="outline" title={tx("Not sent to the keyboard: turn it on to see it there")}>
                    {tx("Preview")} </Badge>
                )}
                {frame?.paused && (
                  <Badge variant="outline" className="gap-1">
                    <Moon className="size-3" /> {tx("paused while idle")} </Badge>
                )}
              </CardTitle>
              <CardDescription>{tx("Streamed from this app, so it shows while Zelux75 runs (also from the tray).")}</CardDescription>
            </div>
            <div className="flex flex-wrap items-center justify-end gap-3">
              <Button
                size="sm"
                variant="outline"
                disabled={busy || savingBoot}
                onClick={saveBootLighting}
                title={tx("Store this colour frame in keyboard flash memory so it lights up right when you power on your PC (before Windows boots).")}
              >
                {savingBoot ? <Loader2 className="animate-spin" /> : <HardDriveDownload />}
                {tx("Save for boot")}
              </Button>
              <div className="flex items-center gap-2 text-sm">
                <span className={cn(!state.running && "text-foreground font-medium")}>{tx("Off")}</span>
                <Switch checked={state.running} disabled={busy} onCheckedChange={toggle} aria-label={tx("Animation")} />
                <span className={cn(state.running && "text-foreground font-medium")}>{tx("On")}</span>
              </div>
            </div>
          </CardHeader>
          <CardContent>
            <Keyboard
              keys={catalog.keys}
              selected={new Set()}
              look={(i) => {
                const c = colours.get(i);
                return c ? { fill: toHex(c) } : {};
              }}
            />
          </CardContent>
        </Card>

        <Card>
          {isCustom ? (
            <CardHeader>
              <CardTitle className="text-base">{tx("Your frames")}</CardTitle>
              <CardDescription>
                {tx("Paint each frame, set how long it shows and how long it fades into the next. The preview above plays it; Speed makes the whole loop faster or slower. Up to 60 frames.")} </CardDescription>
            </CardHeader>
          ) : isImage ? (
            <CardHeader>
              <CardTitle className="text-base">{tx("Picture")}</CardTitle>
              <CardDescription>
                {tx("A GIF plays with its own timing; a still picture just shows. Bold, simple images look best: the keyboard is only about 16 keys wide.")} </CardDescription>
            </CardHeader>
          ) : (
            <CardHeader>
              <CardTitle className="text-base">{tx("Colours")}</CardTitle>
              <CardDescription>{tx("Up to")} {MAX_COLOURS}{tx(". The animation blends from one to the next.")}</CardDescription>
            </CardHeader>
          )}
          <CardContent className="grid gap-4">
            {isCustom ? (
              <FrameEditor catalog={catalog} frames={s.frames} onChange={(frames) => set({ frames })} />
            ) : isImage ? (
              <>
                <div className="flex flex-wrap items-center gap-3">
                  <Button variant="outline" onClick={chooseImage} disabled={importing}>
                    {importing ? <Loader2 className="animate-spin" /> : <ImageIcon />}
                    {s.image ? tx("Choose another") : tx("Choose a GIF or picture")}
                  </Button>
                  {s.image ? (
                    <span className="text-sm">
                      {fileName(s.image)}
                      {info?.path === s.image && (
                        <span className="text-muted-foreground">
                          {" "}
                          {tx("·")} {info.frames === 1 ? tx("still picture") : `${info.frames} ${tx("frames,")} ${info.seconds.toFixed(1)} ${tx("s")}`}
                        </span>
                      )}
                    </span>
                  ) : (
                    <span className="text-muted-foreground text-sm">{tx("No picture yet.")}</span>
                  )}
                </div>
                <div className="grid gap-2">
                  <Label>{tx("Fit")}</Label>
                  <ToggleGroup type="single" variant="outline" value={s.fit} onValueChange={(v) => v && set({ fit: v as ImageFit })} className="justify-start">
                    {FITS.map((f) => (
                      <ToggleGroupItem key={f.id} value={f.id} title={tx(f.help)}>
                        {tx(f.label)}
                      </ToggleGroupItem>
                    ))}
                  </ToggleGroup>
                  <p className="text-muted-foreground text-xs">{tx(FITS.find((f) => f.id === s.fit)?.help ?? "")}{tx(".")}</p>
                </div>
              </>
            ) : (
              <>
                <ColourList colors={s.colors} onChange={(colors) => set({ colors })} />
                <ColourPresets onPick={(colors) => set({ colors })} />
              </>
            )}
            <div className="flex flex-wrap items-center gap-2">
              <span className="text-muted-foreground text-sm">{tx("Ready-made:")}</span>
              {ready.map((p) => (
                <Button key={p.name} size="sm" variant="outline" className="gap-2" onClick={() => set({ ...p.settings, image: s.image, fit: s.fit, frames: s.frames })}>
                  <span className="flex">
                    {p.swatch.slice(0, 3).map((c, i) => (
                      <span key={i} className="-ml-1 size-3 rounded-full border border-black/40 first:ml-0" style={{ background: toHex(c) }} />
                    ))}
                  </span>
                  {tx(p.name)}
                </Button>
              ))}
            </div>
            <PresetBar
              title={tx("My presets")}
              saves="this animation: its type, colours or picture, speed, brightness and direction"
              items={mine.map((p) => ({ name: p.name, swatch: (p.swatch?.length ? p.swatch : p.settings.colors).map(toHex) }))}
              onLoad={(name) => {
                const p = mine.find((x) => x.name === name);
                if (p) {
                  setImageColors(p.swatch ?? []);
                  set(p.settings);
                }
              }}
              onSave={async (name) => {
                try {
                  setMine((await api.animPresetSave(name, s, isImage ? (imageColors.length ? imageColors : s.colors) : s.colors)).animations);
                  toast.success(`${tx("Saved “")}${name.trim()}”`);
                  return true;
                } catch (e) {
                  toast.error(tx("Can't save the preset"), { description: friendly(e) });
                  return false;
                }
              }}
              onDelete={async (name) => {
                setMine((await api.presetDelete("animation", name)).animations);
              }}
            />
          </CardContent>
        </Card>

        <Card>
          <CardContent className="grid gap-6 pt-6 md:grid-cols-2">
            <Level label={tx("Speed")} value={s.speed} min={0.1} max={3} step={0.1} text={`${s.speed.toFixed(1)}×`} onChange={(v) => set({ speed: v })} />
            <Level
              label={tx("Brightness")}
              value={s.brightness}
              min={0.05}
              max={1}
              step={0.05}
              text={`${Math.round(s.brightness * 100)}%`}
              onChange={(v) => set({ brightness: v })}
            />
            <div className={cn("grid gap-3", !usesDirection && "pointer-events-none opacity-40")}>
              <Label>{tx("Direction")}</Label>
              <ToggleGroup type="single" variant="outline" value={s.direction} onValueChange={(v) => v && set({ direction: v as AnimDirection })} className="justify-start">
                {DIRECTIONS.map((d) => (
                  <ToggleGroupItem key={d.id} value={d.id} aria-label={d.id}>
                    <d.icon />
                  </ToggleGroupItem>
                ))}
              </ToggleGroup>
            </div>
          </CardContent>
        </Card>

        <p className="text-muted-foreground flex items-start gap-2 text-xs">
          <Info className="mt-0.5 size-3.5 shrink-0" />
          {tx("The keyboard can't store animations like these: its own multicolour effects use a fixed rainbow. So this streams about 14 frames a second (about 11 over Bluetooth), pauses when the computer is idle (see Device → App), and the keyboard shows its own effect again about 2 seconds after the app stops. Over 2.4G and Bluetooth a frame holds about 11 colours, so pictures show with fewer shades; over the USB cable every key gets its own colour.")} </p>
      </div>
    </div>
  );
}

function Level(props: { label: string; value: number; min: number; max: number; step: number; text: string; onChange: (v: number) => void }) {
  return (
    <div className="grid gap-3">
      <div className="flex items-center justify-between text-sm">
        <span className="font-medium">{props.label}</span>
        <span className="text-muted-foreground tabular-nums">{props.text}</span>
      </div>
      <Slider min={props.min} max={props.max} step={props.step} value={[props.value]} onValueChange={([v]) => props.onChange(v)} />
    </div>
  );
}
