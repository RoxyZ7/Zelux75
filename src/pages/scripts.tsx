import { tx } from "@/lib/locale";
import { useEffect, useState } from "react";
import { Code2, Play, Save, RefreshCw } from "lucide-react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";
import { api } from "@/lib/api";
import { friendly } from "@/lib/errors";

const SAMPLE = `// Return [red, green, blue] values from 0 to 255.\nfn render(t, x, y, row, key) {\n  let wave = (sin(t * 3.0 + x * 8.0) + 1.0) / 2.0;\n  [0, (wave * 180.0) as int, 255]\n}`;

export function ScriptsPage() {
  const [name,setName]=useState(()=>tx("My effect")); const [source,setSource]=useState(SAMPLE); const [items,setItems]=useState<string[]>([]);
  const refresh=()=>api.scriptsList().then(setItems).catch(e=>toast.error(tx("Scripts"),{description:friendly(e)}));
  useEffect(()=>{refresh();},[]);
  const save=async()=>{try{await api.scriptSave(name,source);refresh();toast.success(tx("Script saved"));}catch(e){toast.error(tx("Script error"),{description:friendly(e)});}};
  const play=async(n=name)=>{try{await api.scriptPlay(n);toast.success(tx("Effect is playing"));}catch(e){toast.error(tx("Could not play script"),{description:friendly(e)});}};
  return <div className="mx-auto grid max-w-5xl gap-5 p-6"><header><div className="flex items-center gap-2"><Code2 className="size-5 text-primary"/><h1 className="text-2xl font-semibold">{tx("Rhai Scripts")}</h1></div><p className="mt-1 text-sm text-muted-foreground">{tx("Write bounded effects that render keyboard colors. Scripts run with operation and call-depth limits.")}</p></header>
    <Card><CardHeader><CardTitle>{tx("Effect editor")}</CardTitle><CardDescription>{tx("Implement")} <code>{tx("render(t, x, y, row, key)")}</code> {tx("and return an RGB array. Scripts are stored locally as .rhai files.")}</CardDescription></CardHeader><CardContent className="grid gap-3"><div className="grid max-w-sm gap-2"><Label>{tx("Script name")}</Label><Input value={name} onChange={e=>setName(e.target.value)} maxLength={100}/></div><Textarea value={source} onChange={e=>setSource(e.target.value)} className="min-h-72 font-mono text-sm" spellCheck={false}/><div className="flex gap-2"><Button onClick={save}><Save/> {tx("Save script")}</Button><Button variant="secondary" onClick={()=>play()}><Play/> {tx("Compile & play")}</Button></div></CardContent></Card>
    <Card><CardHeader><CardTitle>{tx("Saved effects")}</CardTitle><CardDescription>{tx("Each effect is compiled into frames and uses the shared HID transport.")}</CardDescription></CardHeader><CardContent className="grid gap-2">{items.length?items.map(item=><div key={item} className="flex items-center justify-between rounded border p-3"><span>{item}{tx(".rhai")}</span><Button variant="outline" onClick={()=>play(item)}><Play/> {tx("Play")}</Button></div>):<p className="text-sm text-muted-foreground">{tx("No scripts saved.")}</p>}<Button variant="ghost" className="w-fit" onClick={refresh}><RefreshCw/> {tx("Refresh")}</Button></CardContent></Card>
  </div>;
}
