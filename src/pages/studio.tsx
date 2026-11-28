import { useEffect, useState } from "react";
import { Layers3, Play, Save, Plus, Trash2, RefreshCw } from "lucide-react";
import { open } from "@tauri-apps/plugin-dialog";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { api, StudioComposition, StudioLayer } from "@/lib/api";
import { friendly } from "@/lib/errors";

const newLayer = (): StudioLayer => ({ name: "Static layer", visible: true, opacity: 1, blend: "normal", mask: [], content: { type: "static", color: [80, 180, 255] } });

export function StudioPage() {
  const [name, setName] = useState("My composition");
  const [layers, setLayers] = useState<StudioLayer[]>([newLayer()]);
  const [saved, setSaved] = useState<string[]>([]);
  const refresh = () => api.studioList().then(setSaved).catch((e) => toast.error("Studio", { description: friendly(e) }));
  useEffect(() => { refresh(); }, []);
  const composition: StudioComposition = { version: 1, name, layers };
  const save = async () => { try { await api.studioSave(composition); refresh(); toast.success("Composition saved as .klx"); } catch (e) { toast.error("Save failed", { description: friendly(e) }); } };
  const importFolder = async () => { const dir = await open({ directory: true, title: "Import frame folder" }); if (typeof dir !== "string") return; try { const imported = await api.studioImportFolder(dir, name); setLayers(imported.layers); await api.studioSave(imported); refresh(); toast.success(`Imported ${imported.layers[0]?.content.type === "frames" ? imported.layers[0].content.frames.length : 0} frames`); } catch (e) { toast.error("Import failed", { description: friendly(e) }); } };
  const importKlx = async () => { const file = await open({ multiple: false, title: "Import Keylux composition", filters: [{ name: "Keylux composition", extensions: ["klx"] }] }); if (typeof file !== "string") return; try { const imported = await api.studioImportKlx(file); setName(imported.name); setLayers(imported.layers); refresh(); toast.success(".klx composition imported"); } catch (e) { toast.error("Import failed", { description: friendly(e) }); } };
  const play = async (item = name) => { try { await api.studioPlay(item); toast.success(`Playing ${item}`); } catch (e) { toast.error("Playback failed", { description: friendly(e) }); } };
  const change = (index: number, layer: StudioLayer) => setLayers((all) => all.map((item, i) => i === index ? layer : item));
  return <div className="mx-auto grid max-w-5xl gap-5 p-6">
    <header><div className="flex items-center gap-2"><Layers3 className="size-5 text-primary"/><h1 className="text-2xl font-semibold">Studio</h1></div><p className="mt-1 text-sm text-muted-foreground">Build layered lighting compositions and play them through the shared keyboard frame stream.</p></header>
    <Card><CardHeader><CardTitle>Composition</CardTitle><CardDescription>Version 1 .klx projects are stored in the Zelux75 settings folder.</CardDescription></CardHeader>
      <CardContent className="grid gap-4"><div className="flex flex-wrap items-end gap-3"><div className="grid min-w-56 gap-2"><Label htmlFor="comp-name">Name</Label><Input id="comp-name" value={name} onChange={(e) => setName(e.target.value)} maxLength={80}/></div><Button variant="outline" onClick={importKlx}>Import .klx</Button><Button variant="outline" onClick={importFolder}>Import frame folder</Button><Button variant="outline" onClick={() => setLayers((all) => [...all, newLayer()])}><Plus/> Add static layer</Button><Button onClick={save}><Save/> Save .klx</Button><Button variant="secondary" onClick={() => play()}><Play/> Play</Button></div>
        <div className="grid gap-3">{layers.map((layer, i) => <div key={i} className="grid gap-3 rounded-lg border p-3 md:grid-cols-[1fr_auto_auto_auto_auto]"><div className="grid gap-2"><Label>Layer {i + 1}</Label><Input value={layer.name} onChange={(e) => change(i,{...layer,name:e.target.value})}/><Label className="text-xs">Key mask · comma-separated LED indices 0–125 (empty = all)</Label><Input aria-label="Key mask LED indices" placeholder="e.g. 0, 1, 12, 24" value={layer.mask.map((on,index)=>on?index:null).filter(x=>x!==null).join(", ")} onChange={(e)=>{const selected=new Set(e.target.value.split(",").map(x=>Number(x.trim())).filter(x=>Number.isInteger(x)&&x>=0&&x<126)); change(i,{...layer,mask:e.target.value.trim()?Array.from({length:126},(_,n)=>selected.has(n)):[]});}}/></div><div className="grid gap-2"><Label>Blend</Label><select className="h-9 rounded-md border bg-background px-2" value={layer.blend} onChange={e=>change(i,{...layer,blend:e.target.value as StudioLayer["blend"]})}><option value="normal">Normal</option><option value="add">Add</option><option value="screen">Screen</option><option value="multiply">Multiply / mask</option><option value="max">Max</option></select></div><div className="grid gap-2"><Label>Color</Label><input aria-label="Layer color" type="color" value={`#${layer.content.type === "static" ? layer.content.color.map(x=>x.toString(16).padStart(2,"0")).join("") : "ffffff"}`} onChange={(e)=>{const hex=e.target.value.slice(1); const color=[0,2,4].map((n)=>parseInt(hex.slice(n,n+2),16)) as [number,number,number]; change(i,{...layer,content:{type:"static",color}})}} className="h-9 w-16 cursor-pointer rounded border bg-transparent"/></div><div className="grid gap-2"><Label>Opacity</Label><input aria-label="Layer opacity" type="range" min="0" max="100" value={layer.opacity*100} onChange={(e)=>change(i,{...layer,opacity:Number(e.target.value)/100})}/></div><Button variant="ghost" size="icon" aria-label="Remove layer" onClick={()=>setLayers((all)=>all.filter((_,j)=>j!==i))}><Trash2/></Button></div>)}</div>
      </CardContent></Card>
    <Card><CardHeader><CardTitle>Saved compositions</CardTitle><CardDescription>Layer order is composited into a timeline and sent through the existing protected frame loop.</CardDescription></CardHeader><CardContent className="grid gap-2">{saved.length ? saved.map((item)=><div key={item} className="flex items-center justify-between rounded border p-3"><span>{item}.klx</span><Button variant="outline" onClick={()=>play(item)}><Play/> Play</Button></div>) : <p className="text-sm text-muted-foreground">No compositions saved yet.</p>}<Button variant="ghost" className="w-fit" onClick={refresh}><RefreshCw/> Refresh</Button></CardContent></Card>
  </div>;
}
