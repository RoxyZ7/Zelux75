import { tx } from "@/lib/locale";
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
import { Language } from "@/lib/locale";

const newLayer = (): StudioLayer => ({ name: tx("Static layer"), visible: true, opacity: 1, blend: "normal", mask: [], content: { type: "static", color: [80, 180, 255] } });

const STUDIO_TH: Record<string, string> = {
  "Studio": "สตูดิโอ", "Build layered lighting compositions and play them through the shared keyboard frame stream.": "สร้างเอฟเฟกต์แสงแบบหลายชั้นและเล่นผ่านระบบส่งภาพแสงของคีย์บอร์ด",
  "Composition": "ชุดเอฟเฟกต์", "Version 1 .klx projects are stored in the Zelux75 settings folder.": "โปรเจกต์ .klx รุ่น 1 จะบันทึกไว้ในโฟลเดอร์การตั้งค่า Zelux75",
  "Name": "ชื่อ", "Import .klx": "นำเข้า .klx", "Import frame folder": "นำเข้าโฟลเดอร์ภาพ", "Add static layer": "เพิ่มชั้นสีคงที่", "Save .klx": "บันทึก .klx", "Play": "เล่น",
  "Static layer": "ชั้นสีคงที่", "Layer": "ชั้น", "Key mask · comma-separated LED indices 0–125 (empty = all)": "เลือกปุ่ม · ใส่หมายเลข LED 0–125 คั่นด้วยจุลภาค (เว้นว่างเพื่อเลือกทั้งหมด)",
  "Key mask LED indices": "หมายเลข LED ที่เลือก", "e.g. 0, 1, 12, 24": "ตัวอย่าง 0, 1, 12, 24", "Blend": "การผสมสี", "Normal": "ปกติ", "Add": "เพิ่มสี", "Screen": "สว่างขึ้น", "Multiply / mask": "คูณสี / มาสก์", "Max": "ค่าสูงสุด", "Color": "สี", "Layer color": "สีของชั้น", "Opacity": "ความทึบ", "Remove layer": "ลบชั้น",
  "Saved compositions": "ชุดเอฟเฟกต์ที่บันทึกไว้", "Layer order is composited into a timeline and sent through the existing protected frame loop.": "ลำดับชั้นจะถูกรวมเป็นลำดับภาพและส่งผ่านระบบแสดงผลที่มีการป้องกันอยู่", "No compositions saved yet.": "ยังไม่มีชุดเอฟเฟกต์ที่บันทึกไว้", "Refresh": "โหลดใหม่",
  "Save failed": "บันทึกไม่สำเร็จ", "Composition saved as .klx": "บันทึกชุดเอฟเฟกต์เป็น .klx แล้ว", "Import failed": "นำเข้าไม่สำเร็จ", "Import Keylux composition": "นำเข้าชุดเอฟเฟกต์ Keylux", "Keylux composition": "ชุดเอฟเฟกต์ Keylux", "Imported": "นำเข้าแล้ว", "frames": "เฟรม", "Playback failed": "เล่นเอฟเฟกต์ไม่สำเร็จ", "Playing": "กำลังเล่น",
};
const st = (s: string, language: Language) => language === "th" ? (STUDIO_TH[s] ?? s) : s;

export function StudioPage({ language = "en" }: { language?: Language }) {
  const [name, setName] = useState(() => tx("My composition"));
  const [layers, setLayers] = useState<StudioLayer[]>([newLayer()]);
  const [saved, setSaved] = useState<string[]>([]);
  const refresh = () => api.studioList().then(setSaved).catch((e) => toast.error(st(tx("Studio"), language), { description: friendly(e) }));
  useEffect(() => { refresh(); }, []);
  const composition: StudioComposition = { version: 1, name, layers };
  const save = async () => { try { await api.studioSave(composition); refresh(); toast.success(st(tx("Composition saved as .klx"), language)); } catch (e) { toast.error(st(tx("Save failed"), language), { description: friendly(e) }); } };
  const importFolder = async () => { const dir = await open({ directory: true, title: tx("Import frame folder") }); if (typeof dir !== "string") return; try { const imported = await api.studioImportFolder(dir, name); setLayers(imported.layers); await api.studioSave(imported); refresh(); toast.success(`${tx("Imported")} ${imported.layers[0]?.content.type === "frames" ? imported.layers[0].content.frames.length : 0} ${tx("frames")}`); } catch (e) { toast.error(tx("Import failed"), { description: friendly(e) }); } };
  const importKlx = async () => { const file = await open({ multiple: false, title: tx("Import Keylux composition"), filters: [{ name: tx("Keylux composition"), extensions: ["klx"] }] }); if (typeof file !== "string") return; try { const imported = await api.studioImportKlx(file); setName(imported.name); setLayers(imported.layers); refresh(); toast.success(tx(".klx composition imported")); } catch (e) { toast.error(tx("Import failed"), { description: friendly(e) }); } };
  const play = async (item = name) => { try { await api.studioPlay(item); toast.success(`Playing ${item}`); } catch (e) { toast.error(tx("Playback failed"), { description: friendly(e) }); } };
  const change = (index: number, layer: StudioLayer) => setLayers((all) => all.map((item, i) => i === index ? layer : item));
  return <div className="mx-auto grid max-w-5xl gap-5 p-6">
    <header><div className="flex items-center gap-2"><Layers3 className="size-5 text-primary"/><h1 className="text-2xl font-semibold">{st("Studio", language)}</h1></div><p className="mt-1 text-sm text-muted-foreground">{st("Build layered lighting compositions and play them through the shared keyboard frame stream.", language)}</p></header>
    <Card><CardHeader><CardTitle>{st("Composition", language)}</CardTitle><CardDescription>{st("Version 1 .klx projects are stored in the Zelux75 settings folder.", language)}</CardDescription></CardHeader>
      <CardContent className="grid gap-4"><div className="flex flex-wrap items-end gap-3"><div className="grid min-w-56 gap-2"><Label htmlFor="comp-name">{st("Name", language)}</Label><Input id="comp-name" value={name} onChange={(e) => setName(e.target.value)} maxLength={80}/></div><Button variant="outline" onClick={importKlx}>{st("Import .klx", language)}</Button><Button variant="outline" onClick={importFolder}>{st("Import frame folder", language)}</Button><Button variant="outline" onClick={() => setLayers((all) => [...all, newLayer()])}><Plus/> {st("Add static layer", language)}</Button><Button onClick={save}><Save/> {st("Save .klx", language)}</Button><Button variant="secondary" onClick={() => play()}><Play/> {st("Play", language)}</Button></div>
        <div className="grid gap-3">{layers.map((layer, i) => <div key={i} className="grid gap-3 rounded-lg border p-3 md:grid-cols-[1fr_auto_auto_auto_auto]"><div className="grid gap-2"><Label>{st("Layer", language)} {i + 1}</Label><Input value={layer.name} onChange={(e) => change(i,{...layer,name:e.target.value})}/><Label className="text-xs">{st("Key mask · comma-separated LED indices 0–125 (empty = all)", language)}</Label><Input aria-label={st("Key mask LED indices", language)} placeholder={st("e.g. 0, 1, 12, 24", language)} value={layer.mask.map((on,index)=>on?index:null).filter(x=>x!==null).join(", ")} onChange={(e)=>{const selected=new Set(e.target.value.split(",").map(x=>Number(x.trim())).filter(x=>Number.isInteger(x)&&x>=0&&x<126)); change(i,{...layer,mask:e.target.value.trim()?Array.from({length:126},(_,n)=>selected.has(n)):[]});}}/></div><div className="grid gap-2"><Label>{st("Blend", language)}</Label><select aria-label={st("Blend", language)} className="h-9 rounded-md border bg-background px-2" value={layer.blend} onChange={e=>change(i,{...layer,blend:e.target.value as StudioLayer["blend"]})}><option value="normal">{st("Normal", language)}</option><option value="add">{st("Add", language)}</option><option value="screen">{st("Screen", language)}</option><option value="multiply">{st("Multiply / mask", language)}</option><option value="max">{st("Max", language)}</option></select></div><div className="grid gap-2"><Label>{st("Color", language)}</Label><input aria-label={st("Layer color", language)} type="color" value={`#${layer.content.type === "static" ? layer.content.color.map(x=>x.toString(16).padStart(2,"0")).join("") : "ffffff"}`} onChange={(e)=>{const hex=e.target.value.slice(1); const color=[0,2,4].map((n)=>parseInt(hex.slice(n,n+2),16)) as [number,number,number]; change(i,{...layer,content:{type:"static",color}})}} className="h-9 w-16 cursor-pointer rounded border bg-transparent"/></div><div className="grid gap-2"><Label>{st("Opacity", language)}</Label><input aria-label={st("Opacity", language)} type="range" min="0" max="100" value={layer.opacity*100} onChange={(e)=>change(i,{...layer,opacity:Number(e.target.value)/100})}/></div><Button variant="ghost" size="icon" aria-label={st("Remove layer", language)} onClick={()=>setLayers((all)=>all.filter((_,j)=>j!==i))}><Trash2/></Button></div>)}</div>
      </CardContent></Card>
    <Card><CardHeader><CardTitle>{st("Saved compositions", language)}</CardTitle><CardDescription>{st("Layer order is composited into a timeline and sent through the existing protected frame loop.", language)}</CardDescription></CardHeader><CardContent className="grid gap-2">{saved.length ? saved.map((item)=><div key={item} className="flex items-center justify-between rounded border p-3"><span>{item}{tx(".klx")}</span><Button variant="outline" onClick={()=>play(item)}><Play/> {st("Play", language)}</Button></div>) : <p className="text-sm text-muted-foreground">{st("No compositions saved yet.", language)}</p>}<Button variant="ghost" className="w-fit" onClick={refresh}><RefreshCw/> {st("Refresh", language)}</Button></CardContent></Card>
  </div>;
}
