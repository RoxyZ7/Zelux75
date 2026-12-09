import { useEffect, useState } from "react";
import { Download, FolderOpen, HardDriveDownload, Layers3, Loader2, Play, Plus, RefreshCw, Save, Trash2 } from "lucide-react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Keyboard } from "@/components/keyboard";
import { api, Catalog, Rgb, Snapshot, StudioComposition, StudioLayer, toHex } from "@/lib/api";
import { friendly } from "@/lib/errors";
import { Language, tr, tx } from "@/lib/locale";

const newLayer = (): StudioLayer => ({
  name: tx("Static layer"),
  visible: true,
  opacity: 1,
  blend: "normal",
  mask: [],
  content: { type: "static", color: [80, 180, 255] },
});

export function StudioPage({
  catalog,
  language = "en",
  onBoardChange,
  studioPlaying = false,
}: {
  catalog?: Catalog | null;
  language?: Language;
  onBoardChange?: (s: Snapshot) => void;
  studioPlaying?: boolean;
}) {
  const [name, setName] = useState(() => tx("My composition"));
  const [layers, setLayers] = useState<StudioLayer[]>([newLayer()]);
  const [saved, setSaved] = useState<string[]>([]);
  const [previewColors, setPreviewColors] = useState<Rgb[]>([]);
  const [savingBoot, setSavingBoot] = useState<string | null>(null);

  const t = (s: string) => tr(s, language);
  const refresh = () =>
    api
      .studioList()
      .then(setSaved)
      .catch((e) => toast.error(t("Studio"), { description: friendly(e) }));

  useEffect(() => {
    refresh();
  }, []);

  const composition: StudioComposition = { version: 1, name, layers };

  useEffect(() => {
    let cancelled = false;
    api
      .studioBootFrame({ composition })
      .then((res) => {
        if (!cancelled) setPreviewColors(res.colors);
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [name, layers]);

  const saveComp = async () => {
    try {
      await api.studioSave(composition);
      refresh();
      toast.success(t("Composition saved as .klx"));
    } catch (e) {
      toast.error(t("Save failed"), { description: friendly(e) });
    }
  };

  const importFolder = async () => {
    const dir = await open({ directory: true, title: t("Import frame folder") });
    if (typeof dir !== "string") return;
    try {
      const imported = await api.studioImportFolder(dir, name);
      setLayers(imported.layers);
      await api.studioSave(imported);
      refresh();
      const count = imported.layers[0]?.content.type === "frames" ? imported.layers[0].content.frames.length : 0;
      toast.success(`${t("Imported")} ${count} ${t("frames")}`);
    } catch (e) {
      toast.error(t("Import failed"), { description: friendly(e) });
    }
  };

  const importKlx = async () => {
    const file = await open({
      multiple: false,
      title: t("Import Keylux composition"),
      filters: [{ name: t("Keylux composition"), extensions: ["klx"] }],
    });
    if (typeof file !== "string") return;
    try {
      const imported = await api.studioImportKlx(file);
      setName(imported.name);
      setLayers(imported.layers);
      refresh();
      toast.success(t(".klx composition imported"));
    } catch (e) {
      toast.error(t("Import failed"), { description: friendly(e) });
    }
  };

  const exportKlx = async (savedName?: string) => {
    const targetName = savedName ?? (name.trim() || "composition");
    const file = await save({
      defaultPath: `${targetName}.klx`,
      filters: [{ name: t("Keylux composition"), extensions: ["klx"] }],
    });
    if (typeof file !== "string") return;
    try {
      await api.studioExportKlx(file, savedName ? { name: savedName } : { composition });
      toast.success(t("Export .klx"), { description: file });
    } catch (e) {
      toast.error(t("Save failed"), { description: friendly(e) });
    }
  };

  const loadComp = async (item: string) => {
    try {
      const loaded = await api.studioLoad(item);
      setName(loaded.name);
      setLayers(loaded.layers);
      toast.success(`${t("Load")}: ${loaded.name}`);
    } catch (e) {
      toast.error(t("Import failed"), { description: friendly(e) });
    }
  };

  const deleteComp = async (item: string) => {
    try {
      setSaved(await api.studioDelete(item));
    } catch (e) {
      toast.error(t("Save failed"), { description: friendly(e) });
    }
  };

  const play = async (item = name) => {
    try {
      await api.studioPlay(item);
      toast.success(`${t("Playing")} ${item}`);
    } catch (e) {
      toast.error(t("Playback failed"), { description: friendly(e) });
    }
  };

  const saveForBoot = async (savedName?: string) => {
    const tag = savedName ?? "__editor__";
    setSavingBoot(tag);
    try {
      const boot = await api.studioBootFrame(savedName ? { name: savedName } : { composition });
      const snap = await api.setCustom(boot.colors, !studioPlaying);
      onBoardChange?.(snap);
      if (boot.frame_count > 1) {
        toast.success(t("Saved first frame to keyboard memory"), {
          description: t("This composition has multiple frames — frame 1 was saved to keyboard flash memory for power-on."),
        });
      } else {
        toast.success(t("Saved to keyboard memory"), {
          description: t("This static colour layout now turns on immediately when you power on your PC (before Windows starts)."),
        });
      }
    } catch (e) {
      toast.error(t("Can't save to keyboard"), { description: friendly(e) });
    } finally {
      setSavingBoot(null);
    }
  };

  const change = (index: number, layer: StudioLayer) =>
    setLayers((all) => all.map((item, i) => (i === index ? layer : item)));

  return (
    <div className="mx-auto grid max-w-5xl gap-5 p-6">
      <header>
        <div className="flex items-center gap-2">
          <Layers3 className="size-5 text-primary" />
          <h1 className="text-2xl font-semibold">{t("Studio")}</h1>
        </div>
        <p className="mt-1 text-sm text-muted-foreground">
          {t("Build layered lighting compositions and play them through the shared keyboard frame stream.")}
        </p>
      </header>

      <Card>
        <CardHeader className="flex flex-row flex-wrap items-start justify-between gap-4">
          <div className="grid gap-1.5">
            <CardTitle>{t("Composition")}</CardTitle>
            <CardDescription>{t("Version 1 .klx projects are stored in the Zelux75 settings folder.")}</CardDescription>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <Button
              size="sm"
              variant="outline"
              disabled={savingBoot !== null}
              onClick={() => void saveForBoot()}
              title={t("Frame 1 is saved for boot")}
            >
              {savingBoot === "__editor__" ? <Loader2 className="animate-spin" /> : <HardDriveDownload />}
              {t("Save for boot")}
            </Button>
            <Button size="sm" variant="outline" onClick={() => void exportKlx()}>
              <Download /> {t("Export .klx")}
            </Button>
          </div>
        </CardHeader>
        <CardContent className="grid gap-4">
          {catalog && previewColors.length > 0 && (
            <Keyboard
              keys={catalog.keys}
              selected={new Set()}
              look={(i) => {
                const c = previewColors[i];
                return c && c.some((v) => v) ? { fill: toHex(c) } : {};
              }}
            />
          )}
          <div className="flex flex-wrap items-end gap-3">
            <div className="grid min-w-56 gap-2">
              <Label htmlFor="comp-name">{t("Name")}</Label>
              <Input id="comp-name" value={name} onChange={(e) => setName(e.target.value)} maxLength={80} />
            </div>
            <Button variant="outline" onClick={importKlx}>
              {t("Import .klx")}
            </Button>
            <Button variant="outline" onClick={importFolder}>
              {t("Import frame folder")}
            </Button>
            <Button variant="outline" onClick={() => setLayers((all) => [...all, newLayer()])}>
              <Plus /> {t("Add static layer")}
            </Button>
            <Button onClick={saveComp}>
              <Save /> {t("Save .klx")}
            </Button>
            <Button variant="secondary" onClick={() => void play()}>
              <Play /> {t("Play")}
            </Button>
          </div>

          <div className="grid gap-3">
            {layers.map((layer, i) => (
              <div key={i} className="grid gap-3 rounded-lg border p-3 md:grid-cols-[1fr_auto_auto_auto_auto]">
                <div className="grid gap-2">
                  <Label>
                    {t("Layer")} {i + 1}
                  </Label>
                  <Input value={layer.name} onChange={(e) => change(i, { ...layer, name: e.target.value })} />
                  <Label className="text-xs">
                    {t("Key mask · comma-separated LED indices 0–125 (empty = all)")}
                  </Label>
                  <Input
                    aria-label={t("Key mask LED indices")}
                    placeholder={t("e.g. 0, 1, 12, 24")}
                    value={layer.mask
                      .map((on, index) => (on ? index : null))
                      .filter((x) => x !== null)
                      .join(", ")}
                    onChange={(e) => {
                      const selected = new Set(
                        e.target.value
                          .split(",")
                          .map((x) => Number(x.trim()))
                          .filter((x) => Number.isInteger(x) && x >= 0 && x < 126),
                      );
                      change(i, {
                        ...layer,
                        mask: e.target.value.trim() ? Array.from({ length: 126 }, (_, n) => selected.has(n)) : [],
                      });
                    }}
                  />
                </div>
                <div className="grid gap-2">
                  <Label>{t("Blend")}</Label>
                  <select
                    aria-label={t("Blend")}
                    className="h-9 rounded-md border bg-background px-2"
                    value={layer.blend}
                    onChange={(e) => change(i, { ...layer, blend: e.target.value as StudioLayer["blend"] })}
                  >
                    <option value="normal">{t("Normal")}</option>
                    <option value="add">{t("Add")}</option>
                    <option value="screen">{t("Screen")}</option>
                    <option value="multiply">{t("Multiply / mask")}</option>
                    <option value="max">{t("Max")}</option>
                  </select>
                </div>
                <div className="grid gap-2">
                  <Label>{t("Color")}</Label>
                  <input
                    aria-label={t("Layer color")}
                    type="color"
                    value={`#${
                      layer.content.type === "static"
                        ? layer.content.color.map((x) => x.toString(16).padStart(2, "0")).join("")
                        : "ffffff"
                    }`}
                    onChange={(e) => {
                      const hex = e.target.value.slice(1);
                      const color = [0, 2, 4].map((n) => parseInt(hex.slice(n, n + 2), 16)) as [number, number, number];
                      change(i, { ...layer, content: { type: "static", color } });
                    }}
                    className="h-9 w-16 cursor-pointer rounded border bg-transparent"
                  />
                </div>
                <div className="grid gap-2">
                  <Label>{t("Opacity")}</Label>
                  <input
                    aria-label={t("Opacity")}
                    type="range"
                    min="0"
                    max="100"
                    value={layer.opacity * 100}
                    onChange={(e) => change(i, { ...layer, opacity: Number(e.target.value) / 100 })}
                  />
                </div>
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label={t("Remove layer")}
                  onClick={() => setLayers((all) => all.filter((_, j) => j !== i))}
                >
                  <Trash2 />
                </Button>
              </div>
            ))}
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>{t("Saved compositions")}</CardTitle>
          <CardDescription>
            {t("Layer order is composited into a timeline and sent through the existing protected frame loop.")}
          </CardDescription>
        </CardHeader>
        <CardContent className="grid gap-2">
          {saved.length ? (
            saved.map((item) => (
              <div key={item} className="flex flex-wrap items-center justify-between gap-2 rounded border p-3">
                <span className="font-medium">
                  {item}
                  {t(".klx")}
                </span>
                <div className="flex flex-wrap items-center gap-1.5">
                  <Button size="sm" variant="outline" onClick={() => void loadComp(item)}>
                    <FolderOpen /> {t("Load")}
                  </Button>
                  <Button size="sm" variant="outline" onClick={() => void exportKlx(item)}>
                    <Download /> {t("Export .klx")}
                  </Button>
                  <Button
                    size="sm"
                    variant="outline"
                    disabled={savingBoot !== null}
                    onClick={() => void saveForBoot(item)}
                    title={t("Frame 1 is saved for boot")}
                  >
                    {savingBoot === item ? <Loader2 className="animate-spin" /> : <HardDriveDownload />}
                    {t("Save for boot")}
                  </Button>
                  <Button size="sm" variant="secondary" onClick={() => void play(item)}>
                    <Play /> {t("Play")}
                  </Button>
                  <Button size="icon-sm" variant="ghost" aria-label={t("Delete")} onClick={() => void deleteComp(item)}>
                    <Trash2 />
                  </Button>
                </div>
              </div>
            ))
          ) : (
            <p className="text-sm text-muted-foreground">{t("No compositions saved yet.")}</p>
          )}
          <Button variant="ghost" className="w-fit" onClick={refresh}>
            <RefreshCw /> {t("Refresh")}
          </Button>
        </CardContent>
      </Card>
    </div>
  );
}
