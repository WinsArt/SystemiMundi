// Rechenkern ohne Oberfläche. Das spätere Spiel kann ihn unverändert nutzen.
(function(root){
const GROUPS=[{name:"Bauern",pop:30,need:45},{name:"Stadt",pop:45,need:30},{name:"Oberlauf",pop:15,need:15},{name:"Fischer",pop:10,need:10}];
const RULES={majority:"Mehrheit",veto:"Veto",lottery:"Los",council:"Nutzerrat"};
function rng(seed){let a=seed>>>0;return()=>{a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296}}
// Wetter hängt nur vom Seed ab: alle Regeln erleben dieselben Jahre.
function weather(seed,p){const r=rng(seed);return Array.from({length:p.years},()=>{let w=p.mean+(r()*2-1)*p.spread;if(r()<p.drought/100)w*=0.6;return Math.max(0,w)})}
function allocate(rule,water,p,r){
  const need=GROUPS.map(g=>g.need),total=need.reduce((a,b)=>a+b),prop=(w,n)=>{const s=n.reduce((a,b)=>a+b);return n.map(x=>s?Math.min(x,w*x/s):0)};
  let got,blocked=false;
  if(rule==="majority"){ // Stadt + Bauern stellen 75 % und bedienen sich zuerst
    const win=[need[0],need[1],0,0],first=prop(water,win),rest=Math.max(0,water-first[0]-first[1]),other=prop(rest,[0,0,need[2],need[3]]);got=first.map((x,i)=>x+other[i]);
  }else if(rule==="veto"){
    got=prop(water,need);blocked=got.some((x,i)=>x/need[i]<p.vetoAt/100);if(blocked)got=prop(water*(1-p.vetoLoss/100),need);
  }else if(rule==="lottery"){
    const order=[0,1,2,3];for(let i=3;i>0;i--){const j=Math.floor(r()*(i+1));[order[i],order[j]]=[order[j],order[i]]}
    let left=water;got=[0,0,0,0];for(const i of order){got[i]=Math.min(need[i],left);left-=got[i]}
  }else{ // Rat: erst ein Anteil nach Köpfen, dann nach Restbedarf; Sitzungen kosten Wasser
    const w=water*(1-p.councilLoss/100),pops=GROUPS.map(g=>g.pop),b=pops.map((x,i)=>Math.min(need[i],w*p.base/100*x/100)),rest=prop(Math.max(0,w-b.reduce((a,c)=>a+c)),need.map((x,i)=>x-b[i]));got=b.map((x,i)=>x+rest[i]);
  }
  return{ratio:got.map((x,i)=>x/need[i]),used:got.reduce((a,b)=>a+b),usable:Math.min(water,total),blocked};
}
function run(rule,seed,p){
  const r=rng(seed*7919+13),sat=[70,70,70,70],low=[0,0,0,0],split=[null,null,null,null],history=[];let worst=0,lost=0,usable=0;
  weather(seed,p).forEach((water,year)=>{
    const a=allocate(rule,water,p,r),voice=(rule==="veto"||rule==="council")?p.voice:0;
    a.ratio.forEach((q,i)=>{const target=Math.max(0,Math.min(100,100*q+voice));sat[i]=0.7*sat[i]+0.3*target;low[i]=sat[i]<p.splitAt?low[i]+1:0;if(low[i]>=3&&split[i]===null)split[i]=year+1});
    worst+=Math.min(...a.ratio);lost+=a.usable-a.used;usable+=a.usable;history.push({water,ratio:a.ratio,sat:[...sat],blocked:a.blocked});
  });
  return{history,split,peaceful:split.every(x=>x===null),worst:worst/p.years,lost:usable?lost/usable:0};
}
function compare(p,runs){return Object.keys(RULES).map(rule=>{let peace=0,worst=0,lost=0;for(let s=1;s<=runs;s++){const o=run(rule,s,p);peace+=o.peaceful;worst+=o.worst;lost+=o.lost}return{rule,name:RULES[rule],peace:100*peace/runs,worst:100*worst/runs,lost:100*lost/runs}})}
const api={GROUPS,RULES,run,compare};
if(typeof module!=="undefined")module.exports=api;else root.Sim=api;
})(this);
