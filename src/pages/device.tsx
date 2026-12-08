import { tx } from "@/lib/locale";
import { open } from "@tauri-apps/plugin-dialog";
import { toast } from "sonner";
import { Download, Upload, RotateCcw } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { Separator } from "@/components/ui/separator";
import { useEffect, useState } from "react";
import { api, AppSettings, Board, Catalog, ColorCalibration } from "@/lib/api";
import type { Run } from "@/lib/run";
import { friendly } from "@/lib/errors";
import { Language, tr } from "@/lib/locale";

const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);
const SIDE_HELP = ["Off", "Fills top to bottom", "Breathing", "Always on"];
const KNOB_HELP = ["Turn = volume, press = mute", "Turn = brightness, press = next effect"];

function sleepText(s: number) {
  return s === 0 ? "Never" : `${s / 60} min`;
}

export function DevicePage(props: {
  board: Board;
  catalog: Catalog;
  busy: boolean;
  run: Run;
  setBusy: (b: boolean) => void;
  reload: () => Promise<void>;
  language: Language;
  onLanguageChange: (language: Language) => void;
  onAutoUpdateChange?: (on: boolean) => void;
}) {
  const { board, catalog, busy, run, setBusy, reload, language, onLanguageChange, onAutoUpdateChange } = props;
  const d = board.device;

  const pickFolder = async (title: string) => {
    const folder = await open({ directory: true, title });
    return typeof folder === "string" ? folder : null;
  };

  const backup = async () => {
    const folder = await pickFolder(tx("Folder for the backup"));
    if (!folder) return;
    setBusy(true);
    try {
      const saved = await api.backup(folder);
      toast.success(`${tx("Backup saved")} (${saved.length} ${tx("tables")})`, { description: folder });
    } catch (e) {
      toast.error(tx("Backup failed"), { description: friendly(e) });
    } finally {
      setBusy(false);
    }
  };

  const restore = async () => {
    const folder = await pickFolder(tx("Backup folder to restore"));
    if (!folder) return;
    setBusy(true);
    try {
      const done = await api.restore(folder);
      toast.success(`${tx("Restored")} ${done.length} ${tx("tables")}`, { description: folder });
      await reload();
    } catch (e) {
      toast.error(tx("Restore failed"), { description: friendly(e) });
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="grid gap-4 lg:grid-cols-2">
      <Card>
        <CardHeader>
          <CardTitle>{tr("Settings", language)}</CardTitle>
          <CardDescription>{tr("Stored on the keyboard.", language)}</CardDescription>
        </CardHeader>
        <CardContent className="grid gap-5">
          <Setting label={tr("Side light", language)} help={tr(SIDE_HELP[d.side_mode], language)}>
            <ToggleGroup
              type="single"
              variant="outline"
              value={String(d.side_mode)}
              disabled={busy}
              onValueChange={(v) => v && run(`Side light: ${catalog.side_modes[+v]}`, () => api.setDevice({ side_mode: +v }))}
            >
              {catalog.side_modes.map((m, i) => (
                <ToggleGroupItem key={m} value={String(i)} size="sm">
                  {cap(m)}
                </ToggleGroupItem>
              ))}
            </ToggleGroup>
          </Setting>
          <Separator />
          <Setting label={tr("Knob", language)} help={tr(KNOB_HELP[d.knob_mode], language)}>
            <ToggleGroup
              type="single"
              variant="outline"
              value={String(d.knob_mode)}
              disabled={busy}
              onValueChange={(v) => v && run(`Knob: ${catalog.knob_modes[+v]}`, () => api.setDevice({ knob_mode: +v }))}
            >
              {catalog.knob_modes.map((m, i) => (
                <ToggleGroupItem key={m} value={String(i)} size="sm">
                  {cap(m)}
                </ToggleGroupItem>
              ))}
            </ToggleGroup>
          </Setting>
          <Separator />
          <Setting label={tr("OS mode", language)} help={tr("Same as Fn+W / Fn+Q / Fn+E", language)}>
            <ToggleGroup
              type="single"
              variant="outline"
              value={String(d.os_mode)}
              disabled={busy}
              onValueChange={(v) => v && run(`OS mode: ${catalog.os_modes[+v]}`, () => api.setDevice({ os_mode: +v }))}
            >
              {catalog.os_modes.map((m, i) => (
                <ToggleGroupItem key={m} value={String(i)} size="sm">
                  {cap(m)}
                </ToggleGroupItem>
              ))}
            </ToggleGroup>
          </Setting>
          <Separator />
          <Setting label={tr("Lock Windows key", language)} help={tr("Lock Windows key", language)}>
            <Switch
              checked={d.win_lock}
              disabled={busy}
              onCheckedChange={(v) => run(`Windows key ${v ? "locked" : "unlocked"}`, () => api.setDevice({ win_lock: v }))}
            />
          </Setting>
          <Separator />
          <Setting label={tr("Sleep after", language)} help={tr("2.4G and Bluetooth only", language)}>
            <Select
              value={String(d.sleep)}
              disabled={busy}
              onValueChange={(v) => run(`Sleep: ${sleepText(+v)}`, () => api.setDevice({ sleep: +v }))}
            >
              <SelectTrigger className="w-32">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {[...new Set([...catalog.sleep_choices, d.sleep])]
                  .sort((a, b) => a - b)
                  .map((s) => (
                    <SelectItem key={s} value={String(s)}>
                      {sleepText(s)}
                    </SelectItem>
                  ))}
              </SelectContent>
            </Select>
          </Setting>
        </CardContent>
      </Card>

      <div className="grid content-start gap-4">
      <AppCard language={language} onLanguageChange={onLanguageChange} onAutoUpdateChange={onAutoUpdateChange} />
      <CalibrationCard language={language} />
      <Card className="self-start">
        <CardHeader>
          <CardTitle>{tr("Backup", language)}</CardTitle>
          <CardDescription>
            {language === "th" ? "สำรองผังคีย์ทั้ง 4 เลเยอร์ แสงไฟ ชุดสี และสีรายปุ่มเป็นไฟล์ hex รูปแบบเดียวกับ " : "Keymaps (all four layers), lighting, colour palettes and per-key colours, as hex files. Same format as "}{" "}
            <code>{tx("aula backup")}</code>{tx(", so backups work with both tools.")} </CardDescription>
        </CardHeader>
        <CardContent className="flex flex-wrap gap-2">
          <Button variant="secondary" disabled={busy} onClick={backup}>
            <Download /> {tr("Back up…", language)}
          </Button>
          <Button variant="outline" disabled={busy} onClick={restore}>
            <Upload /> {tr("Restore…", language)}
          </Button>
        </CardContent>
      </Card>
      </div>
    </div>
  );
}

function CalibrationCard({ language }: { language: Language }) {
  const [value, setValue] = useState<ColorCalibration>({ red: 100, green: 100, blue: 100 });
  useEffect(() => { api.calibrationGet().then(setValue).catch(() => {}); }, []);
  const update = async (key: keyof ColorCalibration, next: number) => {
    const changed = { ...value, [key]: next };
    setValue(changed);
    try { setValue(await api.calibrationSet(changed)); }
    catch (e) { toast.error(tx("Color calibration"), { description: friendly(e) }); }
  };
  const reset = async () => {
    const defaults = { red: 100, green: 100, blue: 100 };
    try { setValue(await api.calibrationSet(defaults)); }
    catch (e) { toast.error(tx("Color calibration"), { description: friendly(e) }); }
  };
  const testWhite = async () => { try { await api.calibrationTest(); toast.success(tx("White test sent to the keyboard")); } catch (e) { toast.error(tx("Test failed"), { description: friendly(e) }); } };
  return <Card>
    <CardHeader><CardTitle>{tr("Color calibration", language)}</CardTitle><CardDescription>{tr("Adjust each LED channel to compensate for switch and keycap color. Applies to streamed lighting.", language)}</CardDescription></CardHeader>
    <CardContent className="grid gap-4">
      {(["red", "green", "blue"] as const).map((channel) => <Setting key={channel} label={`${cap(channel)} · ${value[channel]}%`}>
        <input aria-label={`${channel} calibration`} className="w-44 accent-primary" type="range" min="0" max="100" value={value[channel]} onChange={(e) => update(channel, Number(e.target.value))} />
      </Setting>)}
      <div className="flex items-center justify-between rounded-md border p-3"><span>{tr("Test white", language)}</span><span className="size-8 rounded-full border shadow-[0_0_20px_white]" style={{backgroundColor:`rgb(${Math.round(value.red*2.55)},${Math.round(value.green*2.55)},${Math.round(value.blue*2.55)})`}} /></div>
      <Button variant="secondary" className="w-fit" onClick={testWhite}>{tr("Send white test to keyboard", language)}</Button>
      <Button variant="outline" className="w-fit" onClick={reset}><RotateCcw /> {tr("Reset 100%", language)}</Button>
    </CardContent>
  </Card>;
}

const IDLE_CHOICES = [0, 1, 2, 5, 10, 15, 30, 60];

/** App behaviour: start with Windows, keep running in the tray, pause animations when idle. */
function AppCard({ language, onLanguageChange, onAutoUpdateChange }: { language: Language; onLanguageChange: (language: Language) => void; onAutoUpdateChange?: (on: boolean) => void }) {
  const [s, setS] = useState<AppSettings | null>(null);
  useEffect(() => {
    api.appSettingsGet().then(setS).catch(() => {});
  }, []);
  if (!s) return null;
  const change = async (c: Partial<AppSettings>) => {
    try {
      const next = await api.appSettingsSet(c);
      setS(next);
      if (c.auto_update !== undefined) onAutoUpdateChange?.(next.auto_update);
    } catch (e) {
      toast.error(tx("App setting"), { description: friendly(e) });
    }
  };
  return (
    <Card>
      <CardHeader>
        <CardTitle>{tr("App", language)}</CardTitle>
        <CardDescription>{tr("Animations and audio lighting run while Zelux75 does.", language)}</CardDescription>
      </CardHeader>
      <CardContent className="grid gap-5">
        <Setting label={tr("Language", language)} help={tr("Choose the interface language.", language)}>
          <Select value={language} onValueChange={(v) => onLanguageChange(v as Language)}>
            <SelectTrigger className="w-32"><SelectValue /></SelectTrigger>
            <SelectContent>
              <SelectItem value="th">{tx("Thai")}</SelectItem>
              <SelectItem value="en">{tx("English")}</SelectItem>
            </SelectContent>
          </Select>
        </Setting>
        <Separator />
        <Setting label={tr("Start with Windows", language)} help={tr("Starts hidden in the tray and resumes your animation", language)}>
          <Switch checked={s.start_with_windows} onCheckedChange={(v) => change({ start_with_windows: v })} />
        </Setting>
        <Separator />
        <Setting label={tr("Keep running in the tray", language)} help={tr("Closing the window doesn't quit", language)}>
          <Switch checked={s.close_to_tray} onCheckedChange={(v) => change({ close_to_tray: v })} />
        </Setting>
        <Separator />
        <Setting label={tr("Auto-update from GitHub", language)} help={tr("Automatically download and install new releases when available", language)}>
          <Switch checked={s.auto_update} onCheckedChange={(v) => change({ auto_update: v })} />
        </Setting>
        <Separator />
        <Setting label={tr("Pause animations when idle", language)} help={tr("Lets the keyboard sleep; a key press resumes", language)}>
          <Select value={String(s.idle_pause_minutes)} onValueChange={(v) => change({ idle_pause_minutes: +v })}>
            <SelectTrigger className="w-32">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {[...new Set([...IDLE_CHOICES, s.idle_pause_minutes])]
                .sort((a, b) => a - b)
                .map((m) => (
                  <SelectItem key={m} value={String(m)}>
                    {m === 0 ? "Never" : `After ${m} min`}
                  </SelectItem>
                ))}
            </SelectContent>
          </Select>
        </Setting>
      </CardContent>
    </Card>
  );
}

function Setting({ label, help, children }: { label: string; help?: string; children: React.ReactNode }) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-3">
      <div className="grid gap-0.5">
        <Label>{label}</Label>
        {help && <span className="text-muted-foreground text-xs">{help}</span>}
      </div>
      {children}
    </div>
  );
}
