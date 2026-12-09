import { tx } from "@/lib/locale";
import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { AppWindow, ArrowDown, ArrowUp, Plus, RefreshCw, Save, Search, Trash2, Usb } from "lucide-react";
import { toast } from "sonner";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Switch } from "@/components/ui/switch";
import {
  api,
  AppLightingAction,
  AppProfile,
  AppProfileFallback,
  AppProfilesState,
  Catalog,
  Presets,
  RunningApp,
} from "@/lib/api";
import { friendly } from "@/lib/errors";

function normalizeLighting(p: AppProfile): AppLightingAction {
  if (p.lighting) return p.lighting;
  return p.composition.trim() ? { kind: "studio", name: p.composition.trim() } : { kind: "none" };
}

function normalizeProfile(p: AppProfile): AppProfile {
  const lighting = normalizeLighting(p);
  return {
    process: p.process,
    enabled: p.enabled,
    composition: lighting.kind === "studio" ? lighting.name : p.composition,
    lighting,
    keymap_preset: p.keymap_preset ?? null,
  };
}

const emptyRule = (): AppProfile => ({
  process: "",
  composition: "",
  enabled: true,
  lighting: { kind: "none" },
  keymap_preset: null,
});

export function AppProfilesPage({ catalog }: { catalog?: Catalog | null }) {
  const [on, setOn] = useState(true);
  const [fallback, setFallback] = useState<AppProfileFallback>("restore");
  const [profiles, setProfiles] = useState<AppProfile[]>([]);
  const [active, setActive] = useState<AppProfilesState["active"]>(null);
  const [presets, setPresets] = useState<Presets | null>(null);
  const [studios, setStudios] = useState<string[]>([]);
  const [pickingFor, setPickingFor] = useState<number | null>(null);
  const [runningApps, setRunningApps] = useState<RunningApp[]>([]);
  const [loadingApps, setLoadingApps] = useState(false);
  const [search, setSearch] = useState("");

  useEffect(() => {
    api
      .appProfilesStateGet()
      .then((st) => {
        setOn(st.on);
        setFallback(st.fallback);
        setProfiles(st.profiles.map(normalizeProfile));
        setActive(st.active);
      })
      .catch(() => {});
    api.presetsGet().then(setPresets).catch(() => {});
    api.studioList().then(setStudios).catch(() => {});

    const unlisten = listen<AppProfilesState>("app-profile-state", (ev) => {
      setActive(ev.payload.active);
    });
    return () => {
      void unlisten.then((f) => f());
    };
  }, []);

  const persist = async (next?: { on?: boolean; fallback?: AppProfileFallback; profiles?: AppProfile[] }) => {
    try {
      const payload = {
        on: next?.on ?? on,
        fallback: next?.fallback ?? fallback,
        profiles: (next?.profiles ?? profiles).map((p) => {
          const lighting = normalizeLighting(p);
          return {
            process: p.process.trim(),
            enabled: p.enabled,
            composition: lighting.kind === "studio" ? lighting.name : "",
            lighting,
            keymap_preset: p.keymap_preset || null,
          };
        }),
      };
      const st = await api.appProfilesStateSet(payload);
      setOn(st.on);
      setFallback(st.fallback);
      setProfiles(st.profiles.map(normalizeProfile));
      setActive(st.active);
      toast.success(tx("Application profiles saved"));
    } catch (e) {
      toast.error(tx("Could not save profiles"), { description: friendly(e) });
    }
  };

  const openPicker = async (index: number) => {
    setPickingFor(index);
    setSearch("");
    setLoadingApps(true);
    try {
      setRunningApps(await api.listRunningProcesses());
    } catch {
      setRunningApps([]);
    } finally {
      setLoadingApps(false);
    }
  };

  const refreshApps = async () => {
    setLoadingApps(true);
    try {
      setRunningApps(await api.listRunningProcesses());
    } finally {
      setLoadingApps(false);
    }
  };

  const updateRow = (index: number, patch: Partial<AppProfile>) => {
    setProfiles((all) => all.map((p, i) => (i === index ? normalizeProfile({ ...p, ...patch }) : p)));
  };

  const moveRow = (index: number, delta: -1 | 1) => {
    const nextIdx = index + delta;
    if (nextIdx < 0 || nextIdx >= profiles.length) return;
    setProfiles((all) => {
      const copy = all.slice();
      const [item] = copy.splice(index, 1);
      copy.splice(nextIdx, 0, item);
      return copy;
    });
  };

  const changeLightingKind = (index: number, kind: AppLightingAction["kind"]) => {
    let action: AppLightingAction = { kind: "none" };
    if (kind === "studio") action = { kind: "studio", name: studios[0] ?? "" };
    else if (kind === "perkey") action = { kind: "perkey", name: presets?.perkey[0]?.name ?? "" };
    else if (kind === "animation") action = { kind: "animation", name: presets?.animations[0]?.name ?? "" };
    else if (kind === "effect") action = { kind: "effect", hw: catalog?.effects[0]?.hw ?? 1 };
    updateRow(index, { lighting: action });
  };

  const filteredApps = runningApps.filter((a) => {
    const q = search.trim().toLowerCase();
    if (!q) return true;
    return a.title.toLowerCase().includes(q) || a.process.toLowerCase().includes(q);
  });

  return (
    <div className="mx-auto grid max-w-5xl gap-5 p-6">
      <header className="flex flex-wrap items-start justify-between gap-4">
        <div>
          <div className="flex items-center gap-2">
            <AppWindow className="size-5 text-primary" />
            <h1 className="text-2xl font-semibold">{tx("Application profiles")}</h1>
          </div>
          <p className="text-muted-foreground mt-1 text-sm">
            {tx("Switch the active keyboard lighting when a Windows app comes to the foreground.")}
          </p>
        </div>
        <div className="flex items-center gap-3">
          <Label htmlFor="app-profiles-on">{tx("Auto-switch")}</Label>
          <Switch
            id="app-profiles-on"
            checked={on}
            onCheckedChange={(v) => {
              setOn(v);
              void persist({ on: v });
            }}
          />
        </div>
      </header>

      <Card>
        <CardContent className="flex flex-wrap items-center justify-between gap-4 pt-6">
          <div className="flex items-center gap-2.5 text-sm">
            <span
              className={
                active
                  ? "size-2.5 rounded-full bg-emerald-500"
                  : on
                    ? "bg-amber-400 size-2.5 rounded-full"
                    : "bg-muted-foreground/40 size-2.5 rounded-full"
              }
            />
            {active ? (
              <span>
                <strong>{tx("Active now:")}</strong> {active.process}
              </span>
            ) : (
              <span className="text-muted-foreground">{tx("Watching foreground window")}</span>
            )}
          </div>
          <div className="flex items-center gap-2.5">
            <Label className="text-sm">{tx("When no rule matches")}</Label>
            <Select
              value={fallback}
              onValueChange={(v) => {
                const fb = v as AppProfileFallback;
                setFallback(fb);
                void persist({ fallback: fb });
              }}
            >
              <SelectTrigger className="w-56">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="restore">{tx("Restore previous lighting")}</SelectItem>
                <SelectItem value="keep">{tx("Keep current")}</SelectItem>
              </SelectContent>
            </Select>
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardHeader className="flex flex-row flex-wrap items-start justify-between gap-4">
          <div className="grid gap-1">
            <CardTitle>{tx("Rules")}</CardTitle>
            <CardDescription>
              {tx("Enter the executable name (for example VALORANT-Win64-Shipping.exe) and a saved Studio composition. Earlier enabled rules take priority.")}
            </CardDescription>
          </div>
          <div className="flex gap-2">
            <Button variant="outline" onClick={() => setProfiles((all) => [...all, emptyRule()])}>
              <Plus /> {tx("Add rule")}
            </Button>
            <Button onClick={() => void persist()}>
              <Save /> {tx("Save profiles")}
            </Button>
          </div>
        </CardHeader>
        <CardContent className="grid gap-4">
          {profiles.length === 0 && (
            <p className="text-muted-foreground text-sm">{tx("No rules yet. Click Add rule below to get started.")}</p>
          )}
          {profiles.map((profile, i) => {
            const lighting = normalizeLighting(profile);
            const isActive = Boolean(active && profile.enabled && active.process.toLowerCase() === profile.process.toLowerCase());
            return (
              <div key={i} className="grid gap-3 rounded-lg border p-4">
                <div className="flex flex-wrap items-center gap-2">
                  <Badge variant="outline">#{i + 1}</Badge>
                  {isActive && (
                    <Badge className="gap-1.5">
                      <span className="size-1.5 rounded-full bg-current" />
                      {tx("Active")}
                    </Badge>
                  )}
                  <div className="flex min-w-52 flex-1 items-center gap-2">
                    <Input
                      value={profile.process}
                      onChange={(e) => updateRow(i, { process: e.target.value })}
                      placeholder={tx("Code.exe")}
                      aria-label={tx("Process name")}
                    />
                    <Button size="sm" variant="outline" onClick={() => void openPicker(i)}>
                      {tx("Pick open app…")}
                    </Button>
                  </div>
                  <div className="flex items-center gap-2">
                    <Label className="text-xs">{tx("Enabled")}</Label>
                    <Switch checked={profile.enabled} onCheckedChange={(v) => updateRow(i, { enabled: v })} />
                  </div>
                  <div className="flex items-center gap-1">
                    <Button
                      size="icon-sm"
                      variant="ghost"
                      aria-label={tx("Move up")}
                      disabled={i === 0}
                      onClick={() => moveRow(i, -1)}
                    >
                      <ArrowUp />
                    </Button>
                    <Button
                      size="icon-sm"
                      variant="ghost"
                      aria-label={tx("Move down")}
                      disabled={i === profiles.length - 1}
                      onClick={() => moveRow(i, 1)}
                    >
                      <ArrowDown />
                    </Button>
                    <Button
                      size="icon-sm"
                      variant="ghost"
                      aria-label={tx("Remove profile")}
                      onClick={() => setProfiles((all) => all.filter((_, j) => j !== i))}
                    >
                      <Trash2 />
                    </Button>
                  </div>
                </div>

                <div className="grid gap-3 pt-1 md:grid-cols-2">
                  <div className="grid gap-1.5">
                    <Label className="text-muted-foreground text-xs">{tx("Keyboard lighting")}</Label>
                    <div className="flex flex-wrap gap-2">
                      <Select value={lighting.kind} onValueChange={(k) => changeLightingKind(i, k as AppLightingAction["kind"])}>
                        <SelectTrigger className="w-40">
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          <SelectItem value="none">{tx("No change")}</SelectItem>
                          <SelectItem value="perkey">{tx("Per-key preset")}</SelectItem>
                          <SelectItem value="animation">{tx("Animation preset")}</SelectItem>
                          <SelectItem value="effect">{tx("Built-in effect")}</SelectItem>
                          <SelectItem value="studio">{tx("Studio (.klx)")}</SelectItem>
                        </SelectContent>
                      </Select>

                      {lighting.kind === "studio" && (
                        <Select
                          value={lighting.name}
                          onValueChange={(name) => updateRow(i, { lighting: { kind: "studio", name } })}
                        >
                          <SelectTrigger className="min-w-44 flex-1">
                            <SelectValue placeholder={tx("Select preset")} />
                          </SelectTrigger>
                          <SelectContent>
                            {studios.map((s) => (
                              <SelectItem key={s} value={s}>
                                {s}.klx
                              </SelectItem>
                            ))}
                          </SelectContent>
                        </Select>
                      )}

                      {lighting.kind === "perkey" && (
                        <Select
                          value={lighting.name}
                          onValueChange={(name) => updateRow(i, { lighting: { kind: "perkey", name } })}
                        >
                          <SelectTrigger className="min-w-44 flex-1">
                            <SelectValue placeholder={tx("Select preset")} />
                          </SelectTrigger>
                          <SelectContent>
                            {(presets?.perkey ?? []).map((p) => (
                              <SelectItem key={p.name} value={p.name}>
                                {p.name}
                              </SelectItem>
                            ))}
                          </SelectContent>
                        </Select>
                      )}

                      {lighting.kind === "animation" && (
                        <Select
                          value={lighting.name}
                          onValueChange={(name) => updateRow(i, { lighting: { kind: "animation", name } })}
                        >
                          <SelectTrigger className="min-w-44 flex-1">
                            <SelectValue placeholder={tx("Select preset")} />
                          </SelectTrigger>
                          <SelectContent>
                            {(presets?.animations ?? []).map((p) => (
                              <SelectItem key={p.name} value={p.name}>
                                {p.name}
                              </SelectItem>
                            ))}
                          </SelectContent>
                        </Select>
                      )}

                      {lighting.kind === "effect" && (
                        <Select
                          value={String(lighting.hw)}
                          onValueChange={(v) => updateRow(i, { lighting: { kind: "effect", hw: Number(v) } })}
                        >
                          <SelectTrigger className="min-w-44 flex-1">
                            <SelectValue />
                          </SelectTrigger>
                          <SelectContent>
                            {(catalog?.effects ?? []).map((ef) => (
                              <SelectItem key={ef.hw} value={String(ef.hw)}>
                                {ef.label}
                              </SelectItem>
                            ))}
                          </SelectContent>
                        </Select>
                      )}
                    </div>
                  </div>

                  <div className="grid gap-1.5">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <Label className="text-muted-foreground text-xs">{tx("Keys / macro profile")}</Label>
                      {profile.keymap_preset && (
                        <Badge variant="outline" className="gap-1 text-[11px]">
                          <Usb className="size-3" /> {tx("Writes to keyboard (USB / 2.4G recommended)")}
                        </Badge>
                      )}
                    </div>
                    <Select
                      value={profile.keymap_preset ?? "__none__"}
                      onValueChange={(v) => updateRow(i, { keymap_preset: v === "__none__" ? null : v })}
                    >
                      <SelectTrigger>
                        <SelectValue />
                      </SelectTrigger>
                      <SelectContent>
                        <SelectItem value="__none__">{tx("No change")}</SelectItem>
                        {(presets?.keymap ?? []).map((km) => (
                          <SelectItem key={km.name} value={km.name}>
                            {km.name}
                          </SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                  </div>
                </div>
              </div>
            );
          })}
        </CardContent>
      </Card>

      <Dialog open={pickingFor !== null} onOpenChange={(o) => !o && setPickingFor(null)}>
        <DialogContent className="sm:max-w-lg">
          <DialogHeader>
            <DialogTitle>{tx("Pick a running app")}</DialogTitle>
            <DialogDescription>{tx("Click an app to fill its process name automatically.")}</DialogDescription>
          </DialogHeader>
          <div className="flex items-center gap-2">
            <div className="relative flex-1">
              <Search className="text-muted-foreground absolute top-2.5 left-2.5 size-4" />
              <Input
                value={search}
                onChange={(e) => setSearch(e.target.value)}
                placeholder={tx("Search app title or .exe…")}
                className="pl-8"
              />
            </div>
            <Button size="icon" variant="outline" aria-label={tx("Refresh")} disabled={loadingApps} onClick={() => void refreshApps()}>
              <RefreshCw className={loadingApps ? "animate-spin" : ""} />
            </Button>
          </div>
          <div className="grid max-h-72 gap-1.5 overflow-y-auto pr-1">
            {filteredApps.length === 0 ? (
              <p className="text-muted-foreground py-6 text-center text-sm">{tx("No open apps found.")}</p>
            ) : (
              filteredApps.map((app) => (
                <button
                  key={`${app.process}-${app.title}`}
                  type="button"
                  onClick={() => {
                    if (pickingFor !== null) updateRow(pickingFor, { process: app.process });
                    setPickingFor(null);
                  }}
                  className="hover:bg-accent flex items-center justify-between gap-3 rounded-md border px-3 py-2 text-left text-sm transition-colors"
                >
                  <span className="truncate font-medium">{app.title}</span>
                  <Badge variant="outline" className="shrink-0 font-mono text-xs">
                    {app.process}
                  </Badge>
                </button>
              ))
            )}
          </div>
          <DialogFooter>
            <Button variant="ghost" onClick={() => setPickingFor(null)}>
              {tx("Cancel")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}
