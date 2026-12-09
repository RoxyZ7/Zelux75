import { tx } from "@/lib/locale";
import { useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import { toast } from "sonner";
import {
  ArrowLeft,
  ArrowRight,
  CheckCircle2,
  ChevronLeft,
  ChevronRight,
  Copy,
  Crosshair,
  FolderSearch,
  Info,
  Plus,
  Shield,
  ShieldCheck,
  Swords,
  Wrench,
  X,
} from "lucide-react";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { Keyboard } from "@/components/keyboard";
import { PresetBar } from "@/components/preset-bar";
import { ColourInput } from "@/components/colour-input";
import { cn } from "@/lib/utils";
import {
  api,
  Catalog,
  Cs2Effect,
  Cs2EventKind,
  Cs2Setup,
  Cs2State,
  Cs2Value,
  Dota2Effect,
  Dota2EventKind,
  Dota2Setup,
  Dota2State,
  Dota2Value,
  EffectStyle,
  fromHex,
  GameEventKind,
  LeagueBackground,
  LeagueDead,
  LeagueSetup,
  LeagueState,
  LeagueValue,
  Presets,
  Rgb,
  toHex,
  ValveCfgStatus,
} from "@/lib/api";
import { friendly } from "@/lib/errors";

const LEAGUE_VALUES: { id: LeagueValue; label: string }[] = [
  { id: "health", label: "Health" },
  { id: "resource", label: "Mana / energy" },
  { id: "gold", label: "Gold" },
  { id: "level", label: "Level" },
  { id: "respawn", label: "Respawn countdown" },
];

const LEAGUE_EVENTS: Record<GameEventKind, string> = {
  kill: "Your kill",
  death: "Your death",
  assist: "Your assist",
  firstblood: "First blood (yours)",
  multikill: "Multi-kill (stronger for more)",
  ace: "Ace (your team)",
  dragon: "Dragon (your team)",
  herald: "Herald (your team)",
  baron: "Baron (your team)",
  turret: "Turret taken",
  inhibitor: "Inhibitor taken",
  levelup: "Level up",
  win: "Win",
  lose: "Lose",
};

const CS2_VALUES: { id: Cs2Value; label: string }[] = [
  { id: "health", label: "Health" },
  { id: "armor", label: "Armor" },
  { id: "ammo", label: "Ammo" },
  { id: "money", label: "Money" },
  { id: "bomb", label: "Bomb timer" },
];

const CS2_EVENTS: Record<Cs2EventKind, string> = {
  kill: "Your kill",
  headshot: "Headshot",
  death: "Your death",
  bomb_planted: "Bomb planted",
  bomb_defused: "Bomb defused",
  bomb_exploded: "Bomb exploded",
  round_win: "Round won",
  round_lose: "Round lost",
};

const DOTA2_VALUES: { id: Dota2Value; label: string }[] = [
  { id: "health", label: "Health" },
  { id: "mana", label: "Mana" },
  { id: "gold", label: "Gold" },
  { id: "level", label: "Level" },
  { id: "respawn", label: "Respawn countdown" },
];

const DOTA2_EVENTS: Record<Dota2EventKind, string> = {
  kill: "Your kill",
  death: "Your death",
  roshan: "Roshan",
  aegis: "Aegis",
  buyback: "Buyback",
  win: "Win",
  lose: "Lose",
};

const STYLES: { id: EffectStyle; label: string }[] = [
  { id: "flash", label: "Flash" },
  { id: "pulse", label: "Pulse" },
  { id: "wave", label: "Wave" },
];

const NUMBER_ROW = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];
const F_ROW = ["f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9", "f10", "f11", "f12"];

type Picking = { bar: number } | "countdown" | null;
export type GameId = "league" | "cs2" | "dota2";

interface GenericBar<V extends string> {
  value: V;
  keys: number[];
  full: Rgb;
  empty: Rgb;
  reverse: boolean;
  max: number;
}

function gameBadge(opts: { on?: boolean; live?: boolean; status?: string | null; needsSetup?: boolean }) {
  if (opts.live) {
    return (
      <Badge className="gap-1.5">
        <span className="size-2 animate-pulse rounded-full bg-current" />
        {tx("Lighting your match")}
      </Badge>
    );
  }
  if (opts.on && opts.status) {
    return <Badge variant="destructive">{tx("Connection error")}</Badge>;
  }
  if (opts.on) {
    return (
      <Badge variant="secondary" className="gap-1.5">
        <span className="size-2 rounded-full bg-amber-400" />
        {tx("Waiting for match")}
      </Badge>
    );
  }
  if (opts.needsSetup) {
    return (
      <Badge variant="outline" className="text-amber-400">
        {tx("Setup needed")}
      </Badge>
    );
  }
  return <Badge variant="outline">{tx("Off")}</Badge>;
}

/** First the games to choose from, then the chosen game's lighting. */
export function GamesPage({ catalog, onOpenApps }: { catalog: Catalog; onOpenApps?: () => void }) {
  const [game, setGame] = useState<GameId | null>(null);
  const [league, setLeague] = useState<LeagueState | null>(null);
  const [cs2, setCs2] = useState<Cs2State | null>(null);
  const [dota2, setDota2] = useState<Dota2State | null>(null);

  useEffect(() => {
    if (game !== null) return;
    api.leagueGet().then(setLeague).catch(() => {});
    api.cs2Get().then(setCs2).catch(() => {});
    api.dota2Get().then(setDota2).catch(() => {});
  }, [game]);

  if (game !== null) {
    return (
      <div className="grid gap-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <Button variant="ghost" size="sm" onClick={() => setGame(null)}>
            <ChevronLeft /> {tx("All games")}
          </Button>
          <ToggleGroup type="single" variant="outline" value={game} onValueChange={(v) => v && setGame(v as GameId)}>
            <ToggleGroupItem value="league" size="sm">
              League
            </ToggleGroupItem>
            <ToggleGroupItem value="cs2" size="sm">
              CS2
            </ToggleGroupItem>
            <ToggleGroupItem value="dota2" size="sm">
              Dota 2
            </ToggleGroupItem>
          </ToggleGroup>
        </div>
        {game === "league" && <LeagueLighting catalog={catalog} />}
        {game === "cs2" && <Cs2Lighting catalog={catalog} />}
        {game === "dota2" && <Dota2Lighting catalog={catalog} />}
      </div>
    );
  }

  return (
    <div className="grid gap-4">
      <p className="text-muted-foreground text-sm">{tx("Pick a game. Its lighting takes over the keyboard while you play.")}</p>
      <div className="grid gap-4 md:grid-cols-3">
        <button type="button" className="text-left" onClick={() => setGame("league")}>
          <Card className="hover:border-primary/60 h-full transition-colors">
            <CardHeader>
              <div className="flex items-center justify-between gap-2">
                <Swords className="size-6" />
                {gameBadge({ on: league?.on, live: league?.live, status: league?.status })}
              </div>
              <CardTitle className="pt-2">{tx("League of Legends")}</CardTitle>
              <CardDescription>{tx("Health, mana and gold bars, a dead state, and effects for kills and objectives.")}</CardDescription>
            </CardHeader>
            <CardContent>
              <span className="flex items-center gap-1 text-sm font-medium">
                {tx("Set up")} <ChevronRight className="size-4" />
              </span>
            </CardContent>
          </Card>
        </button>

        <button type="button" className="text-left" onClick={() => setGame("cs2")}>
          <Card className="hover:border-primary/60 h-full transition-colors">
            <CardHeader>
              <div className="flex items-center justify-between gap-2">
                <Crosshair className="size-6" />
                {gameBadge({
                  on: cs2?.on,
                  live: cs2?.live,
                  status: cs2?.status,
                  needsSetup: cs2 ? !cs2.cfg.installed : false,
                })}
              </div>
              <CardTitle className="pt-2">{tx("Counter-Strike 2")}</CardTitle>
              <CardDescription>{tx("Health, armour, ammo and the bomb, from Valve's game state data.")}</CardDescription>
            </CardHeader>
            <CardContent>
              <span className="flex items-center gap-1 text-sm font-medium">
                {tx("Set up")} <ChevronRight className="size-4" />
              </span>
            </CardContent>
          </Card>
        </button>

        <button type="button" className="text-left" onClick={() => setGame("dota2")}>
          <Card className="hover:border-primary/60 h-full transition-colors">
            <CardHeader>
              <div className="flex items-center justify-between gap-2">
                <Shield className="size-6" />
                {gameBadge({
                  on: dota2?.on,
                  live: dota2?.live,
                  status: dota2?.status,
                  needsSetup: dota2 ? !dota2.cfg.installed : false,
                })}
              </div>
              <CardTitle className="pt-2">{tx("Dota 2")}</CardTitle>
              <CardDescription>{tx("Health, mana, gold and Roshan, from Valve's game state data.")}</CardDescription>
            </CardHeader>
            <CardContent>
              <span className="flex items-center gap-1 text-sm font-medium">
                {tx("Set up")} <ChevronRight className="size-4" />
              </span>
            </CardContent>
          </Card>
        </button>
      </div>

      <Card>
        <CardContent className="flex flex-wrap items-center justify-between gap-3 pt-6 text-sm">
          <span className="text-muted-foreground flex items-center gap-2">
            <Info className="size-4 shrink-0" />
            {tx("Other games (e.g. VALORANT) can use App profiles instead.")}
          </span>
          {onOpenApps && (
            <Button variant="outline" size="sm" onClick={onOpenApps}>
              {tx("Go to App profiles")} <ChevronRight className="size-4" />
            </Button>
          )}
        </CardContent>
      </Card>
    </div>
  );
}

// ------------------------------------------------------------ Shared Game Editor Helpers

function GameKeysPicker({
  keys,
  catalog,
  picking,
  target,
  onPickToggle,
  onKeys,
}: {
  keys: number[];
  catalog: Catalog;
  picking: Picking;
  target: Exclude<Picking, null>;
  onPickToggle: (t: Picking) => void;
  onKeys: (k: number[]) => void;
}) {
  const byName = (names: string[]) =>
    names.map((n) => catalog.keys.find((k) => k.name === n)?.index).filter((i): i is number => i !== undefined);
  const active = JSON.stringify(picking) === JSON.stringify(target);
  return (
    <div className="flex flex-wrap items-center gap-1.5">
      <Button size="sm" variant="outline" onClick={() => onKeys(byName(NUMBER_ROW))}>
        {tx("Number row")}
      </Button>
      <Button size="sm" variant="outline" onClick={() => onKeys(byName(F_ROW))}>
        {tx("F1-F12")}
      </Button>
      <Button size="sm" variant={active ? "secondary" : "outline"} onClick={() => onPickToggle(active ? null : target)}>
        {active ? tx("Done picking") : tx("Pick keys")}
      </Button>
      <span className="text-muted-foreground text-xs">
        {keys.length} {tx("keys")}
      </span>
    </div>
  );
}

function GameBackgroundCard({
  background,
  onChange,
}: {
  background: LeagueBackground;
  onChange: (next: LeagueBackground) => void;
}) {
  return (
    <Card>
      <CardHeader>
        <CardTitle className="text-base">{tx("Background")}</CardTitle>
        <CardDescription>{tx("For keys no bar uses.")}</CardDescription>
      </CardHeader>
      <CardContent className="flex flex-wrap items-center gap-3">
        <ToggleGroup
          type="single"
          variant="outline"
          value={background.kind}
          onValueChange={(v) => v && onChange({ ...background, kind: v as LeagueBackground["kind"] })}
        >
          <ToggleGroupItem value="team">{tx("Team colour")}</ToggleGroupItem>
          <ToggleGroupItem value="solid">{tx("One colour")}</ToggleGroupItem>
          <ToggleGroupItem value="off">{tx("Off")}</ToggleGroupItem>
        </ToggleGroup>
        {background.kind === "solid" && (
          <ColourInput
            value={toHex(background.color)}
            onChange={(hex) => onChange({ ...background, color: fromHex(hex) })}
            label={tx("Background colour")}
          />
        )}
      </CardContent>
    </Card>
  );
}

function GameBarsCard<V extends string>({
  bars,
  values,
  thresholdValues,
  catalog,
  picking,
  setPicking,
  onChange,
  defaultAdd,
  resourceNoteValue,
}: {
  bars: GenericBar<V>[];
  values: { id: V; label: string }[];
  thresholdValues: V[];
  catalog: Catalog;
  picking: Picking;
  setPicking: (p: Picking) => void;
  onChange: (bars: GenericBar<V>[]) => void;
  defaultAdd: GenericBar<V>;
  resourceNoteValue?: V;
}) {
  const setBar = (i: number, patch: Partial<GenericBar<V>>) =>
    onChange(bars.map((b, j) => (j === i ? { ...b, ...patch } : b)));

  return (
    <Card>
      <CardHeader>
        <CardTitle className="text-base">{tx("Bars")}</CardTitle>
        <CardDescription>{tx("Values that go up and down, shown across keys.")}</CardDescription>
      </CardHeader>
      <CardContent className="grid gap-4">
        {bars.map((b, i) => (
          <div key={i} className="grid gap-3 rounded-lg border p-3">
            <div className="flex flex-wrap items-center gap-3">
              <Select value={b.value} onValueChange={(v) => setBar(i, { value: v as V })}>
                <SelectTrigger className="w-48">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {values.map((v) => (
                    <SelectItem key={v.id} value={v.id}>
                      {tx(v.label)}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
              <ToggleGroup
                type="single"
                variant="outline"
                value={b.reverse ? "left" : "right"}
                onValueChange={(v) => v && setBar(i, { reverse: v === "left" })}
              >
                <ToggleGroupItem value="right" aria-label={tx("Fills left to right")}>
                  <ArrowRight />
                </ToggleGroupItem>
                <ToggleGroupItem value="left" aria-label={tx("Fills right to left")}>
                  <ArrowLeft />
                </ToggleGroupItem>
              </ToggleGroup>
              {thresholdValues.includes(b.value) && (
                <div className="flex items-center gap-2">
                  <Label htmlFor={`max-${i}`}>{tx("Full at")}</Label>
                  <Input
                    id={`max-${i}`}
                    type="number"
                    min={1}
                    step={100}
                    value={b.max}
                    onChange={(e) => setBar(i, { max: Math.max(1, Number(e.target.value) || 1) })}
                    className="w-24"
                  />
                </div>
              )}
              <Button
                size="icon"
                variant="ghost"
                className="ml-auto"
                aria-label={tx("Remove this bar")}
                onClick={() => {
                  setPicking(null);
                  onChange(bars.filter((_, j) => j !== i));
                }}
              >
                <X />
              </Button>
            </div>
            <GameKeysPicker
              keys={b.keys}
              catalog={catalog}
              picking={picking}
              target={{ bar: i }}
              onPickToggle={setPicking}
              onKeys={(keys) => setBar(i, { keys })}
            />
            <div className="flex flex-wrap items-center gap-4">
              <div className="grid gap-1">
                <Label className="text-xs">{tx("Full")}</Label>
                <ColourInput value={toHex(b.full)} onChange={(hex) => setBar(i, { full: fromHex(hex) })} label={tx("Full colour")} />
              </div>
              <div className="grid gap-1">
                <Label className="text-xs">{tx("Empty")}</Label>
                <ColourInput value={toHex(b.empty)} onChange={(hex) => setBar(i, { empty: fromHex(hex) })} label={tx("Empty colour")} />
              </div>
              {resourceNoteValue && b.value === resourceNoteValue && (
                <span className="text-muted-foreground text-xs">{tx("Black as the full colour uses the resource's own colour.")}</span>
              )}
            </div>
          </div>
        ))}
        <Button variant="outline" className="justify-self-start" onClick={() => onChange([...bars, defaultAdd])}>
          <Plus /> {tx("Add a bar")}
        </Button>
      </CardContent>
    </Card>
  );
}

function GameDeadCard({
  dead,
  catalog,
  picking,
  setPicking,
  onChange,
  showCountdown = true,
}: {
  dead: LeagueDead;
  catalog: Catalog;
  picking: Picking;
  setPicking: (p: Picking) => void;
  onChange: (next: LeagueDead) => void;
  showCountdown?: boolean;
}) {
  return (
    <Card>
      <CardHeader className="flex flex-row items-start justify-between gap-4">
        <div className="grid gap-1.5">
          <CardTitle className="text-base">{tx("While you're dead")}</CardTitle>
          <CardDescription>{tx("Everything dims, and the respawn countdown runs as a bar.")}</CardDescription>
        </div>
        <Switch checked={dead.on} onCheckedChange={(on) => onChange({ ...dead, on })} aria-label={tx("Dead state")} />
      </CardHeader>
      {dead.on && (
        <CardContent className="grid gap-3">
          {showCountdown && (
            <GameKeysPicker
              keys={dead.countdown_keys}
              catalog={catalog}
              picking={picking}
              target="countdown"
              onPickToggle={setPicking}
              onKeys={(countdown_keys) => onChange({ ...dead, countdown_keys })}
            />
          )}
          <div className="flex flex-wrap items-center gap-4">
            <div className="grid gap-1">
              <Label className="text-xs">{tx("Dimmed keys")}</Label>
              <ColourInput value={toHex(dead.dim)} onChange={(hex) => onChange({ ...dead, dim: fromHex(hex) })} label={tx("Dim colour")} />
            </div>
            {showCountdown && (
              <div className="grid gap-1">
                <Label className="text-xs">{tx("Countdown")}</Label>
                <ColourInput
                  value={toHex(dead.countdown)}
                  onChange={(hex) => onChange({ ...dead, countdown: fromHex(hex) })}
                  label={tx("Countdown colour")}
                />
              </div>
            )}
          </div>
        </CardContent>
      )}
    </Card>
  );
}

function ValveSetupCard({
  game,
  cfg,
  port,
  on,
  onCfgUpdated,
}: {
  game: "cs2" | "dota2";
  cfg: ValveCfgStatus;
  port: number;
  on: boolean;
  onCfgUpdated: (cfg: ValveCfgStatus) => void;
}) {
  const [busy, setBusy] = useState(false);

  const autoInstall = async () => {
    setBusy(true);
    try {
      const next = await api.valveCfgInstall(game);
      onCfgUpdated(next);
      toast.success(tx("Config file installed"), { description: next.cfg_path ?? undefined });
    } catch (e) {
      toast.error(tx("Connection error"), { description: friendly(e) });
    } finally {
      setBusy(false);
    }
  };

  const browseInstall = async () => {
    const dir = await open({ directory: true, title: tx("Browse game folder…") });
    if (typeof dir !== "string") return;
    setBusy(true);
    try {
      const next = await api.valveCfgInstall(game, dir);
      onCfgUpdated(next);
      toast.success(tx("Config file installed"), { description: next.cfg_path ?? undefined });
    } catch (e) {
      toast.error(tx("Connection error"), { description: friendly(e) });
    } finally {
      setBusy(false);
    }
  };

  const copyCfg = async () => {
    try {
      const text = await api.valveCfgText(game);
      await navigator.clipboard.writeText(text);
      toast.success(tx("Config file copied"));
    } catch (e) {
      toast.error(tx("Connection error"), { description: friendly(e) });
    }
  };

  return (
    <Card>
      <CardHeader>
        <div className="flex flex-wrap items-center justify-between gap-2">
          <CardTitle className="flex items-center gap-2 text-base">
            <Wrench className="size-4" /> {tx("How to connect")}
          </CardTitle>
          <div className="flex flex-wrap items-center gap-1.5">
            <Badge variant={cfg.installed ? "secondary" : "outline"} className={cn("gap-1", !cfg.installed && "text-amber-400")}>
              <CheckCircle2 className="size-3" />
              {cfg.installed ? tx("Config file installed") : tx("Config file not found")}
            </Badge>
            <Badge variant={on ? "secondary" : "outline"}>
              {tx("Port")} {port}
            </Badge>
          </div>
        </div>
        <CardDescription>
          {tx("Uses Valve's official local Game State Integration. Never touches game memory (VAC safe).")}
        </CardDescription>
      </CardHeader>
      <CardContent className="grid gap-3 text-sm">
        <ol className="text-muted-foreground grid gap-1.5 pl-4 text-xs leading-relaxed list-decimal">
          <li>{tx("Step 1: Install the game config file in your Steam game folder.")}</li>
          <li>{tx("Step 2: Turn on the lighting switch above.")}</li>
          <li>{tx("Step 3: Launch the game and join a match.")}</li>
        </ol>
        {cfg.cfg_path && <p className="text-muted-foreground font-mono text-xs break-all">{cfg.cfg_path}</p>}
        <div className="flex flex-wrap gap-2">
          <Button size="sm" disabled={busy} onClick={() => void autoInstall()}>
            <Wrench /> {tx("Auto-detect & install config")}
          </Button>
          <Button size="sm" variant="outline" disabled={busy} onClick={() => void browseInstall()}>
            <FolderSearch /> {tx("Browse game folder…")}
          </Button>
          <Button size="sm" variant="ghost" onClick={() => void copyCfg()}>
            <Copy /> {tx("Copy .cfg")}
          </Button>
        </div>
      </CardContent>
    </Card>
  );
}

// ------------------------------------------------------------ League of Legends

function LeagueLighting({ catalog }: { catalog: Catalog }) {
  const [state, setState] = useState<LeagueState | null>(null);
  const [frame, setFrame] = useState<[number, Rgb][] | null>(null);
  const [busy, setBusy] = useState(false);
  const [picking, setPicking] = useState<Picking>(null);
  const [mine, setMine] = useState<Presets["league"]>([]);
  const [ready, setReady] = useState<Presets["league_ready"]>([]);
  const pending = useRef<number | null>(null);

  useEffect(() => {
    api.leagueGet().then(setState).catch(() => {});
    api
      .presetsGet()
      .then((p) => {
        setMine(p.league);
        setReady(p.league_ready);
      })
      .catch(() => {});
    const offs = [
      listen<[number, Rgb][]>("league-frame", (e) => setFrame(e.payload)),
      listen<LeagueState>("league-state", (e) => {
        setState((s) => (s ? { ...e.payload, setup: s.setup } : e.payload));
        if (!e.payload.live) setFrame(null);
      }),
      listen<string>("league-error", (e) => toast.error(tx("League lighting"), { description: friendly(e.payload) })),
    ];
    return () => offs.forEach((p) => p.then((off) => off()));
  }, []);

  if (!state) return null;
  const s = state.setup;

  const set = (next: LeagueSetup) => {
    setState({ ...state, setup: next });
    if (pending.current) window.clearTimeout(pending.current);
    pending.current = window.setTimeout(() => api.leagueSet({ setup: next }).catch(() => {}), 120);
  };

  const toggle = async (on: boolean) => {
    setBusy(true);
    try {
      setState({ ...(await api.leagueSet({ on })), setup: s });
    } catch (e) {
      toast.error(tx("Can't change League lighting"), { description: friendly(e) });
    } finally {
      setBusy(false);
    }
  };

  const pickedKeys = picking === null ? [] : picking === "countdown" ? s.dead.countdown_keys : (s.bars[picking.bar]?.keys ?? []);
  const pickKey = (index: number) => {
    const keys = pickedKeys.includes(index) ? pickedKeys.filter((k) => k !== index) : [...pickedKeys, index];
    if (picking === "countdown") set({ ...s, dead: { ...s.dead, countdown_keys: keys } });
    else if (picking) set({ ...s, bars: s.bars.map((b, i) => (i === picking.bar ? { ...b, keys } : b)) });
  };

  const colours = new Map<number, Rgb>(frame ?? []);
  const status = state.status ?? (!state.on ? "Off." : state.live ? "Lighting your match." : "Waiting for a match.");

  return (
    <div className="grid gap-4">
      <Card>
        <CardHeader className="flex flex-row items-start justify-between gap-4">
          <div className="grid gap-1.5">
            <CardTitle className="flex items-center gap-2">
              <Swords className="size-5" /> {tx("League of Legends lighting")}
              {gameBadge({ on: state.on, live: state.live, status: state.status })}
            </CardTitle>
            <CardDescription>{tx(status)}</CardDescription>
          </div>
          <div className="flex items-center gap-2 text-sm">
            <span className={cn(!state.on && "text-foreground font-medium")}>{tx("Off")}</span>
            <Switch checked={state.on} disabled={busy} onCheckedChange={toggle} aria-label={tx("League of Legends lighting")} />
            <span className={cn(state.on && "text-foreground font-medium")}>{tx("On")}</span>
          </div>
        </CardHeader>
        <CardContent className="grid gap-2">
          {picking !== null && <p className="text-sm">{tx("Click keys in the order the bar should fill. Click a key again to take it out.")}</p>}
          <Keyboard
            keys={catalog.keys}
            selected={new Set(pickedKeys)}
            onKey={picking !== null ? (i) => pickKey(i) : undefined}
            look={(i) => {
              if (picking !== null) {
                const at = pickedKeys.indexOf(i);
                return at >= 0 ? { sub: String(at + 1) } : {};
              }
              const c = colours.get(i);
              return c ? { fill: toHex(c) } : {};
            }}
          />
        </CardContent>
      </Card>

      <GameBackgroundCard background={s.background} onChange={(background) => set({ ...s, background })} />

      <GameBarsCard
        bars={s.bars}
        values={LEAGUE_VALUES}
        thresholdValues={["gold"]}
        catalog={catalog}
        picking={picking}
        setPicking={setPicking}
        onChange={(bars) => set({ ...s, bars })}
        defaultAdd={{ value: "health", keys: [], full: [0, 255, 0], empty: [255, 0, 0], reverse: false, max: 3000 }}
        resourceNoteValue="resource"
      />

      <GameDeadCard
        dead={s.dead}
        catalog={catalog}
        picking={picking}
        setPicking={setPicking}
        onChange={(dead) => set({ ...s, dead })}
      />

      <Card>
        <CardHeader>
          <CardTitle className="text-base">{tx("Effects")}</CardTitle>
          <CardDescription>{tx("Short effects for moments in the match, over everything else.")}</CardDescription>
        </CardHeader>
        <CardContent className="grid gap-2">
          {s.events.map((e, i) => {
            const setEffect = (p: Partial<typeof e>) => set({ ...s, events: s.events.map((x, j) => (j === i ? { ...x, ...p } : x)) });
            return (
              <div key={e.event} className={cn("flex flex-wrap items-center gap-3", !e.on && "opacity-60")}>
                <Switch checked={e.on} onCheckedChange={(on) => setEffect({ on })} aria-label={tx(LEAGUE_EVENTS[e.event])} />
                <span className="w-56 text-sm">{tx(LEAGUE_EVENTS[e.event])}</span>
                <Select value={e.style} onValueChange={(v) => setEffect({ style: v as EffectStyle })} disabled={!e.on}>
                  <SelectTrigger size="sm" className="w-28">
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {STYLES.map((st) => (
                      <SelectItem key={st.id} value={st.id}>
                        {tx(st.label)}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
                {e.event === "dragon" && (
                  <Button
                    size="sm"
                    variant={e.color === null ? "secondary" : "outline"}
                    disabled={!e.on}
                    onClick={() => setEffect({ color: e.color === null ? [255, 255, 255] : null })}
                  >
                    {tx("Drake's colour")}
                  </Button>
                )}
                {e.color !== null && (
                  <ColourInput value={toHex(e.color)} onChange={(hex) => setEffect({ color: fromHex(hex) })} label={`${tx(LEAGUE_EVENTS[e.event])} ${tx("colour")}`} />
                )}
                <div className="flex items-center gap-1.5">
                  <Input
                    type="number"
                    min={0.2}
                    max={10}
                    step={0.1}
                    value={e.ms / 1000}
                    disabled={!e.on}
                    onChange={(ev) => setEffect({ ms: Math.round(Math.min(10, Math.max(0.2, Number(ev.target.value) || 0.2)) * 1000) })}
                    className="w-20"
                    aria-label={`${tx(LEAGUE_EVENTS[e.event])} ${tx("duration")}`}
                  />
                  <span className="text-muted-foreground text-sm">{tx("s")}</span>
                </div>
              </div>
            );
          })}
        </CardContent>
      </Card>

      <Card>
        <CardContent className="grid gap-4 pt-6">
          <div className="grid gap-2">
            <Label>{tx("Ready-made")}</Label>
            <div className="flex flex-wrap gap-2">
              {ready.map((p) => (
                <Button
                  key={p.name}
                  variant="outline"
                  onClick={() => {
                    setPicking(null);
                    set(p.setup);
                    toast.success(`${tx("Loaded “")}${tx(p.name)}”`, { description: tx("Change anything, then save it as your own.") });
                  }}
                >
                  <span className="flex -space-x-1" aria-hidden>
                    {[p.setup.background.color, ...p.setup.bars.map((b) => b.full)]
                      .filter((c) => c.some((v) => v > 0))
                      .map((c, i) => (
                        <span key={i} className="border-background size-3 rounded-full border" style={{ background: toHex(c) }} />
                      ))}
                  </span>
                  {tx(p.name)}
                </Button>
              ))}
            </div>
          </div>
          <PresetBar
            title={tx("My League setups")}
            saves="this League setup: background, bars, dead state and effects"
            items={mine.map((p) => ({ name: p.name, swatch: p.setup.bars.map((b) => toHex(b.full)) }))}
            onLoad={(name) => {
              const p = mine.find((x) => x.name === name);
              if (p) {
                setPicking(null);
                set(p.setup);
              }
            }}
            onSave={async (name) => {
              try {
                setMine((await api.leaguePresetSave(name, s)).league);
                toast.success(`${tx("Saved “")}${name.trim()}”`);
                return true;
              } catch (e) {
                toast.error(tx("Can't save the setup"), { description: friendly(e) });
                return false;
              }
            }}
            onDelete={async (name) => {
              setMine((await api.presetDelete("league", name)).league);
            }}
          />
        </CardContent>
      </Card>

      <p className="text-muted-foreground flex items-start gap-2 text-xs">
        <Info className="mt-0.5 size-3.5 shrink-0" />
        {tx("Uses only the match data League itself shares on this PC, so no cooldowns. It works over the USB cable and the 2.4G dongle, takes over when a match starts, and brings back your animation or audio lighting when it ends. Start one during a match and League lighting steps aside until the next.")}
      </p>
      {/* Riot's developer policy asks for this wording where players see it (League only) */}
      <p className="text-muted-foreground text-xs leading-relaxed">
        {tx("Zelux75 isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.")}
      </p>
    </div>
  );
}

// ------------------------------------------------------------ Counter-Strike 2 (Valve GSI)

function Cs2Lighting({ catalog }: { catalog: Catalog }) {
  const [state, setState] = useState<Cs2State | null>(null);
  const [frame, setFrame] = useState<[number, Rgb][] | null>(null);
  const [busy, setBusy] = useState(false);
  const [picking, setPicking] = useState<Picking>(null);
  const [mine, setMine] = useState<Presets["cs2"]>([]);
  const [ready, setReady] = useState<Presets["cs2_ready"]>([]);
  const pending = useRef<number | null>(null);

  useEffect(() => {
    api.cs2Get().then(setState).catch(() => {});
    api
      .presetsGet()
      .then((p) => {
        setMine(p.cs2);
        setReady(p.cs2_ready);
      })
      .catch(() => {});
    const offs = [
      listen<[number, Rgb][]>("cs2-frame", (e) => setFrame(e.payload)),
      listen<Cs2State>("cs2-state", (e) => {
        setState((s) => (s ? { ...e.payload, setup: s.setup } : e.payload));
        if (!e.payload.live) setFrame(null);
      }),
      listen<string>("cs2-error", (e) => toast.error(tx("Counter-Strike 2 lighting"), { description: friendly(e.payload) })),
    ];
    return () => offs.forEach((p) => p.then((off) => off()));
  }, []);

  if (!state) return null;
  const s = state.setup;

  const set = (next: Cs2Setup) => {
    setState({ ...state, setup: next });
    if (pending.current) window.clearTimeout(pending.current);
    pending.current = window.setTimeout(() => api.cs2Set({ setup: next }).catch(() => {}), 120);
  };

  const toggle = async (on: boolean) => {
    setBusy(true);
    try {
      setState({ ...(await api.cs2Set({ on })), setup: s });
    } catch (e) {
      toast.error(tx("Connection error"), { description: friendly(e) });
    } finally {
      setBusy(false);
    }
  };

  const pickedKeys = picking === null || picking === "countdown" ? [] : (s.bars[picking.bar]?.keys ?? []);
  const pickKey = (index: number) => {
    if (!picking || picking === "countdown") return;
    const keys = pickedKeys.includes(index) ? pickedKeys.filter((k) => k !== index) : [...pickedKeys, index];
    set({ ...s, bars: s.bars.map((b, i) => (i === picking.bar ? { ...b, keys } : b)) });
  };

  const colours = new Map<number, Rgb>(frame ?? []);
  const status = state.status ?? (!state.on ? "Off." : state.live ? "Lighting your match." : "Waiting for a match.");

  return (
    <div className="grid gap-4">
      <Card>
        <CardHeader className="flex flex-row items-start justify-between gap-4">
          <div className="grid gap-1.5">
            <CardTitle className="flex items-center gap-2">
              <Crosshair className="size-5" /> {tx("Counter-Strike 2 lighting")}
              {gameBadge({ on: state.on, live: state.live, status: state.status, needsSetup: !state.cfg.installed })}
            </CardTitle>
            <CardDescription>{tx(status)}</CardDescription>
          </div>
          <div className="flex items-center gap-2 text-sm">
            <span className={cn(!state.on && "text-foreground font-medium")}>{tx("Off")}</span>
            <Switch checked={state.on} disabled={busy} onCheckedChange={toggle} aria-label={tx("Counter-Strike 2 lighting")} />
            <span className={cn(state.on && "text-foreground font-medium")}>{tx("On")}</span>
          </div>
        </CardHeader>
        <CardContent className="grid gap-2">
          {picking !== null && <p className="text-sm">{tx("Click keys in the order the bar should fill. Click a key again to take it out.")}</p>}
          <Keyboard
            keys={catalog.keys}
            selected={new Set(pickedKeys)}
            onKey={picking !== null ? (i) => pickKey(i) : undefined}
            look={(i) => {
              if (picking !== null) {
                const at = pickedKeys.indexOf(i);
                return at >= 0 ? { sub: String(at + 1) } : {};
              }
              const c = colours.get(i);
              return c ? { fill: toHex(c) } : {};
            }}
          />
        </CardContent>
      </Card>

      <ValveSetupCard
        game="cs2"
        cfg={state.cfg}
        port={s.port}
        on={state.on}
        onCfgUpdated={(cfg) => setState({ ...state, cfg })}
      />

      <GameBackgroundCard background={s.background} onChange={(background) => set({ ...s, background })} />

      <GameBarsCard
        bars={s.bars}
        values={CS2_VALUES}
        thresholdValues={["money", "bomb"]}
        catalog={catalog}
        picking={picking}
        setPicking={setPicking}
        onChange={(bars) => set({ ...s, bars })}
        defaultAdd={{ value: "health", keys: [], full: [0, 230, 90], empty: [255, 30, 0], reverse: false, max: 16000 }}
      />

      <Card>
        <CardHeader>
          <CardTitle className="text-base">{tx("Special overlays")}</CardTitle>
        </CardHeader>
        <CardContent className="grid gap-3">
          <label className="flex items-center justify-between gap-3 text-sm">
            <span>{tx("Flashbang glow")}</span>
            <Switch checked={s.flash_overlay} onCheckedChange={(flash_overlay) => set({ ...s, flash_overlay })} />
          </label>
          <label className="flex items-center justify-between gap-3 text-sm">
            <span>{tx("Smoke glow")}</span>
            <Switch checked={s.smoke_overlay} onCheckedChange={(smoke_overlay) => set({ ...s, smoke_overlay })} />
          </label>
          <label className="flex items-center justify-between gap-3 text-sm">
            <span>{tx("C4 timer pulse")}</span>
            <Switch checked={s.bomb_pulse} onCheckedChange={(bomb_pulse) => set({ ...s, bomb_pulse })} />
          </label>
        </CardContent>
      </Card>

      <GameDeadCard
        dead={s.dead}
        catalog={catalog}
        picking={picking}
        setPicking={setPicking}
        onChange={(dead) => set({ ...s, dead })}
        showCountdown={false}
      />

      <Card>
        <CardHeader>
          <CardTitle className="text-base">{tx("Effects")}</CardTitle>
          <CardDescription>{tx("Short effects for moments in the match, over everything else.")}</CardDescription>
        </CardHeader>
        <CardContent className="grid gap-2">
          {s.events.map((e: Cs2Effect, i) => {
            const setEffect = (p: Partial<Cs2Effect>) => set({ ...s, events: s.events.map((x, j) => (j === i ? { ...x, ...p } : x)) });
            return (
              <div key={e.event} className={cn("flex flex-wrap items-center gap-3", !e.on && "opacity-60")}>
                <Switch checked={e.on} onCheckedChange={(on) => setEffect({ on })} aria-label={tx(CS2_EVENTS[e.event])} />
                <span className="w-56 text-sm">{tx(CS2_EVENTS[e.event])}</span>
                <Select value={e.style} onValueChange={(v) => setEffect({ style: v as EffectStyle })} disabled={!e.on}>
                  <SelectTrigger size="sm" className="w-28">
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {STYLES.map((st) => (
                      <SelectItem key={st.id} value={st.id}>
                        {tx(st.label)}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
                <ColourInput value={toHex(e.color)} onChange={(hex) => setEffect({ color: fromHex(hex) })} label={`${tx(CS2_EVENTS[e.event])} ${tx("colour")}`} />
                <div className="flex items-center gap-1.5">
                  <Input
                    type="number"
                    min={0.2}
                    max={10}
                    step={0.1}
                    value={e.ms / 1000}
                    disabled={!e.on}
                    onChange={(ev) => setEffect({ ms: Math.round(Math.min(10, Math.max(0.2, Number(ev.target.value) || 0.2)) * 1000) })}
                    className="w-20"
                    aria-label={`${tx(CS2_EVENTS[e.event])} ${tx("duration")}`}
                  />
                  <span className="text-muted-foreground text-sm">{tx("s")}</span>
                </div>
              </div>
            );
          })}
        </CardContent>
      </Card>

      <Card>
        <CardContent className="grid gap-4 pt-6">
          <div className="grid gap-2">
            <Label>{tx("Ready-made")}</Label>
            <div className="flex flex-wrap gap-2">
              {ready.map((p) => (
                <Button
                  key={p.name}
                  variant="outline"
                  onClick={() => {
                    setPicking(null);
                    set(p.setup);
                    toast.success(`${tx("Loaded “")}${p.name}”`, { description: tx("Change anything, then save it as your own.") });
                  }}
                >
                  {p.name}
                </Button>
              ))}
            </div>
          </div>
          <PresetBar
            title={tx("My CS2 setups")}
            saves="this CS2 setup: background, bars, dead state, overlays and events"
            items={mine.map((p) => ({ name: p.name, swatch: p.setup.bars.map((b) => toHex(b.full)) }))}
            onLoad={(name) => {
              const p = mine.find((x) => x.name === name);
              if (p) {
                setPicking(null);
                set(p.setup);
              }
            }}
            onSave={async (name) => {
              try {
                setMine((await api.cs2PresetSave(name, s)).cs2);
                toast.success(`${tx("Saved “")}${name.trim()}”`);
                return true;
              } catch (e) {
                toast.error(tx("Can't save the setup"), { description: friendly(e) });
                return false;
              }
            }}
            onDelete={async (name) => {
              setMine((await api.presetDelete("cs2", name)).cs2);
            }}
          />
        </CardContent>
      </Card>

      <p className="text-muted-foreground flex items-start gap-2 text-xs">
        <ShieldCheck className="mt-0.5 size-3.5 shrink-0" />
        {tx("Uses Valve's official local Game State Integration. Never touches game memory (VAC safe).")}
      </p>
    </div>
  );
}

// ------------------------------------------------------------ Dota 2 (Valve GSI)

function Dota2Lighting({ catalog }: { catalog: Catalog }) {
  const [state, setState] = useState<Dota2State | null>(null);
  const [frame, setFrame] = useState<[number, Rgb][] | null>(null);
  const [busy, setBusy] = useState(false);
  const [picking, setPicking] = useState<Picking>(null);
  const [mine, setMine] = useState<Presets["dota2"]>([]);
  const [ready, setReady] = useState<Presets["dota2_ready"]>([]);
  const pending = useRef<number | null>(null);

  useEffect(() => {
    api.dota2Get().then(setState).catch(() => {});
    api
      .presetsGet()
      .then((p) => {
        setMine(p.dota2);
        setReady(p.dota2_ready);
      })
      .catch(() => {});
    const offs = [
      listen<[number, Rgb][]>("dota2-frame", (e) => setFrame(e.payload)),
      listen<Dota2State>("dota2-state", (e) => {
        setState((s) => (s ? { ...e.payload, setup: s.setup } : e.payload));
        if (!e.payload.live) setFrame(null);
      }),
      listen<string>("dota2-error", (e) => toast.error(tx("Dota 2 lighting"), { description: friendly(e.payload) })),
    ];
    return () => offs.forEach((p) => p.then((off) => off()));
  }, []);

  if (!state) return null;
  const s = state.setup;

  const set = (next: Dota2Setup) => {
    setState({ ...state, setup: next });
    if (pending.current) window.clearTimeout(pending.current);
    pending.current = window.setTimeout(() => api.dota2Set({ setup: next }).catch(() => {}), 120);
  };

  const toggle = async (on: boolean) => {
    setBusy(true);
    try {
      setState({ ...(await api.dota2Set({ on })), setup: s });
    } catch (e) {
      toast.error(tx("Connection error"), { description: friendly(e) });
    } finally {
      setBusy(false);
    }
  };

  const pickedKeys = picking === null ? [] : picking === "countdown" ? s.dead.countdown_keys : (s.bars[picking.bar]?.keys ?? []);
  const pickKey = (index: number) => {
    const keys = pickedKeys.includes(index) ? pickedKeys.filter((k) => k !== index) : [...pickedKeys, index];
    if (picking === "countdown") set({ ...s, dead: { ...s.dead, countdown_keys: keys } });
    else if (picking) set({ ...s, bars: s.bars.map((b, i) => (i === picking.bar ? { ...b, keys } : b)) });
  };

  const colours = new Map<number, Rgb>(frame ?? []);
  const status = state.status ?? (!state.on ? "Off." : state.live ? "Lighting your match." : "Waiting for a match.");

  return (
    <div className="grid gap-4">
      <Card>
        <CardHeader className="flex flex-row items-start justify-between gap-4">
          <div className="grid gap-1.5">
            <CardTitle className="flex items-center gap-2">
              <Shield className="size-5" /> {tx("Dota 2 lighting")}
              {gameBadge({ on: state.on, live: state.live, status: state.status, needsSetup: !state.cfg.installed })}
            </CardTitle>
            <CardDescription>{tx(status)}</CardDescription>
          </div>
          <div className="flex items-center gap-2 text-sm">
            <span className={cn(!state.on && "text-foreground font-medium")}>{tx("Off")}</span>
            <Switch checked={state.on} disabled={busy} onCheckedChange={toggle} aria-label={tx("Dota 2 lighting")} />
            <span className={cn(state.on && "text-foreground font-medium")}>{tx("On")}</span>
          </div>
        </CardHeader>
        <CardContent className="grid gap-2">
          {picking !== null && <p className="text-sm">{tx("Click keys in the order the bar should fill. Click a key again to take it out.")}</p>}
          <Keyboard
            keys={catalog.keys}
            selected={new Set(pickedKeys)}
            onKey={picking !== null ? (i) => pickKey(i) : undefined}
            look={(i) => {
              if (picking !== null) {
                const at = pickedKeys.indexOf(i);
                return at >= 0 ? { sub: String(at + 1) } : {};
              }
              const c = colours.get(i);
              return c ? { fill: toHex(c) } : {};
            }}
          />
        </CardContent>
      </Card>

      <ValveSetupCard
        game="dota2"
        cfg={state.cfg}
        port={s.port}
        on={state.on}
        onCfgUpdated={(cfg) => setState({ ...state, cfg })}
      />

      <GameBackgroundCard background={s.background} onChange={(background) => set({ ...s, background })} />

      <GameBarsCard
        bars={s.bars}
        values={DOTA2_VALUES}
        thresholdValues={["gold"]}
        catalog={catalog}
        picking={picking}
        setPicking={setPicking}
        onChange={(bars) => set({ ...s, bars })}
        defaultAdd={{ value: "health", keys: [], full: [0, 240, 80], empty: [255, 20, 0], reverse: false, max: 5000 }}
      />

      <GameDeadCard
        dead={s.dead}
        catalog={catalog}
        picking={picking}
        setPicking={setPicking}
        onChange={(dead) => set({ ...s, dead })}
      />

      <Card>
        <CardHeader>
          <CardTitle className="text-base">{tx("Effects")}</CardTitle>
          <CardDescription>{tx("Short effects for moments in the match, over everything else.")}</CardDescription>
        </CardHeader>
        <CardContent className="grid gap-2">
          {s.events.map((e: Dota2Effect, i) => {
            const setEffect = (p: Partial<Dota2Effect>) => set({ ...s, events: s.events.map((x, j) => (j === i ? { ...x, ...p } : x)) });
            return (
              <div key={e.event} className={cn("flex flex-wrap items-center gap-3", !e.on && "opacity-60")}>
                <Switch checked={e.on} onCheckedChange={(on) => setEffect({ on })} aria-label={tx(DOTA2_EVENTS[e.event])} />
                <span className="w-56 text-sm">{tx(DOTA2_EVENTS[e.event])}</span>
                <Select value={e.style} onValueChange={(v) => setEffect({ style: v as EffectStyle })} disabled={!e.on}>
                  <SelectTrigger size="sm" className="w-28">
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {STYLES.map((st) => (
                      <SelectItem key={st.id} value={st.id}>
                        {tx(st.label)}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
                <ColourInput value={toHex(e.color)} onChange={(hex) => setEffect({ color: fromHex(hex) })} label={`${tx(DOTA2_EVENTS[e.event])} ${tx("colour")}`} />
                <div className="flex items-center gap-1.5">
                  <Input
                    type="number"
                    min={0.2}
                    max={10}
                    step={0.1}
                    value={e.ms / 1000}
                    disabled={!e.on}
                    onChange={(ev) => setEffect({ ms: Math.round(Math.min(10, Math.max(0.2, Number(ev.target.value) || 0.2)) * 1000) })}
                    className="w-20"
                    aria-label={`${tx(DOTA2_EVENTS[e.event])} ${tx("duration")}`}
                  />
                  <span className="text-muted-foreground text-sm">{tx("s")}</span>
                </div>
              </div>
            );
          })}
        </CardContent>
      </Card>

      <Card>
        <CardContent className="grid gap-4 pt-6">
          <div className="grid gap-2">
            <Label>{tx("Ready-made")}</Label>
            <div className="flex flex-wrap gap-2">
              {ready.map((p) => (
                <Button
                  key={p.name}
                  variant="outline"
                  onClick={() => {
                    setPicking(null);
                    set(p.setup);
                    toast.success(`${tx("Loaded “")}${p.name}”`, { description: tx("Change anything, then save it as your own.") });
                  }}
                >
                  {p.name}
                </Button>
              ))}
            </div>
          </div>
          <PresetBar
            title={tx("My Dota 2 setups")}
            saves="this Dota 2 setup: background, bars, dead state and events"
            items={mine.map((p) => ({ name: p.name, swatch: p.setup.bars.map((b) => toHex(b.full)) }))}
            onLoad={(name) => {
              const p = mine.find((x) => x.name === name);
              if (p) {
                setPicking(null);
                set(p.setup);
              }
            }}
            onSave={async (name) => {
              try {
                setMine((await api.dota2PresetSave(name, s)).dota2);
                toast.success(`${tx("Saved “")}${name.trim()}”`);
                return true;
              } catch (e) {
                toast.error(tx("Can't save the setup"), { description: friendly(e) });
                return false;
              }
            }}
            onDelete={async (name) => {
              setMine((await api.presetDelete("dota2", name)).dota2);
            }}
          />
        </CardContent>
      </Card>

      <p className="text-muted-foreground flex items-start gap-2 text-xs">
        <ShieldCheck className="mt-0.5 size-3.5 shrink-0" />
        {tx("Uses Valve's official local Game State Integration. Never touches game memory (VAC safe).")}
      </p>
    </div>
  );
}
