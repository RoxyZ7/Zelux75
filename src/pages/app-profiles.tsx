import { tx } from "@/lib/locale";
import { useEffect, useState } from "react";
import { AppWindow, Plus, Save, Trash2 } from "lucide-react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { api, AppProfile } from "@/lib/api";
import { friendly } from "@/lib/errors";

export function AppProfilesPage() {
  const [profiles,setProfiles]=useState<AppProfile[]>([]); const [compositions,setCompositions]=useState<string[]>([]);
  useEffect(()=>{api.appProfilesGet().then(setProfiles).catch(e=>toast.error(tx("App profiles"),{description:friendly(e)}));api.studioList().then(setCompositions).catch(()=>{});},[]);
  const save=async()=>{try{setProfiles(await api.appProfilesSet(profiles));toast.success(tx("App profiles saved"));}catch(e){toast.error(tx("Could not save profiles"),{description:friendly(e)});}};
  const patch=(i:number,p:Partial<AppProfile>)=>setProfiles(all=>all.map((x,n)=>n===i?{...x,...p}:x));
  return <div className="mx-auto grid max-w-4xl gap-5 p-6"><header><div className="flex items-center gap-2"><AppWindow className="size-5 text-primary"/><h1 className="text-2xl font-semibold">{tx("Application profiles")}</h1></div><p className="mt-1 text-sm text-muted-foreground">{tx("Switch the active keyboard lighting when a Windows app comes to the foreground.")}</p></header>
    <Card><CardHeader><CardTitle>{tx("Rules")}</CardTitle><CardDescription>{tx("Enter the executable name (for example VALORANT-Win64-Shipping.exe) and a saved Studio composition. Earlier enabled rules take priority.")}</CardDescription></CardHeader><CardContent className="grid gap-3">{profiles.map((profile,i)=><div key={i} className="grid gap-3 rounded-lg border p-4 md:grid-cols-[1fr_1fr_auto_auto] md:items-end"><div className="grid gap-2"><Label>{tx("Process name")}</Label><Input placeholder={tx("Code.exe")} value={profile.process} onChange={e=>patch(i,{process:e.target.value})}/></div><div className="grid gap-2"><Label>{tx("Composition")}</Label><Input list={`compositions-${i}`} value={profile.composition} onChange={e=>patch(i,{composition:e.target.value})}/><datalist id={`compositions-${i}`}>{compositions.map(n=><option key={n} value={n}/>)}</datalist></div><div className="flex items-center gap-2 pb-2"><Label>{tx("Enabled")}</Label><Switch checked={profile.enabled} onCheckedChange={enabled=>patch(i,{enabled})}/></div><Button variant="ghost" size="icon" aria-label={tx("Remove profile")} onClick={()=>setProfiles(all=>all.filter((_,n)=>n!==i))}><Trash2/></Button></div>)}<div className="flex gap-2"><Button variant="outline" onClick={()=>setProfiles(all=>[...all,{process:"",composition:"",enabled:true}])}><Plus/> {tx("Add rule")}</Button><Button onClick={save}><Save/> {tx("Save profiles")}</Button></div></CardContent></Card>
  </div>;
}
