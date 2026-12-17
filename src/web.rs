//! Trilingual page for ARA 1339 (EN default, PT, ES): lambe-lambe posters, neon yellow.
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1339 — Poetry Studio</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 10% -10%,#3a3a00,transparent),radial-gradient(800px 500px at 110% 110%,#262600,transparent),#0a0a05;color:#fefce8;overflow-x:hidden}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(245,255,0,.35);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#fef9c3;font-weight:800;cursor:pointer}
.pill button.on{background:#f5ff00;color:#1a1a00;box-shadow:0 0 18px rgba(245,255,0,.55)}
.hero{position:relative;margin-top:26px;min-height:300px}
.poster{position:absolute;border-radius:6px;padding:22px 26px;font-weight:900;line-height:.95;box-shadow:0 18px 40px rgba(0,0,0,.55)}
.poster::before{content:"";position:absolute;top:-14px;left:38%;width:110px;height:28px;background:rgba(254,249,195,.55);transform:rotate(-4deg);border-radius:2px}
.p1{left:0;top:0;transform:rotate(-3deg);background:#f5ff00;color:#111100;font-size:clamp(38px,7vw,84px);max-width:72%}
.p2{right:0;top:120px;transform:rotate(2.5deg);background:#111100;color:#f5ff00;border:3px solid #f5ff00;font-size:clamp(20px,3.4vw,38px);max-width:56%}
.p3{left:6%;top:215px;transform:rotate(-1.5deg);background:#fefce8;color:#111100;font-size:clamp(15px,2.2vw,22px);max-width:60%}
h1{font-size:clamp(30px,5vw,52px);margin:70px 0 4px}.sub{color:#e7e5b8;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(245,255,0,.25);border-radius:24px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(230px,1fr));gap:14px}
.tile{border-radius:18px;padding:18px;background:rgba(245,255,0,.07);border:1px solid rgba(245,255,0,.3);min-width:0}
.tile small{color:#f5ff00;font-weight:800;text-transform:uppercase;letter-spacing:.08em}
.tile b{display:block;font-size:22px;margin-top:8px;overflow-wrap:break-word}
.big{font-size:56px;font-weight:900;color:#f5ff00;line-height:1}
ul{line-height:1.7;padding-left:20px}
.verse{display:flex;flex-wrap:wrap;gap:10px;align-items:center;padding:12px 14px;border-radius:14px;background:rgba(255,255,255,.05);margin-top:10px}
.letter{background:#f5ff00;color:#111100;font-weight:900;border-radius:8px;padding:4px 12px;font-size:20px}
.verse .txt{flex:1 1 260px;min-width:0;overflow-wrap:break-word}
.bar{flex:1 1 160px;height:14px;border-radius:99px;background:rgba(255,255,255,.14);overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#a3a300,#f5ff00)}
.stage label{display:flex;gap:10px;align-items:flex-start;line-height:1.5;margin-top:8px;cursor:pointer}
input[type=number],textarea{width:100%;border-radius:14px;border:1px solid rgba(245,255,0,.35);background:#111100;color:#fefce8;padding:13px;font-family:monospace}
textarea{min-height:120px}
.btn{border:0;border-radius:999px;padding:13px 24px;font-weight:900;background:#f5ff00;color:#111100;cursor:pointer;margin-top:12px;box-shadow:0 0 18px rgba(245,255,0,.4)}
.note{color:#d6d39a;font-size:14px;line-height:1.55;margin-top:14px}
@media(max-width:640px){.p1{max-width:92%}.p2{top:150px;max-width:82%}.p3{top:250px;max-width:88%}h1{margin-top:120px}}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1339</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<section class="hero"><div class="poster p1" data-i18n="poster_word"></div>
<div class="poster p2" id="poster-theme">–</div><div class="poster p3" id="poster-form">–</div></section>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2 data-i18n="brief"></h2>
<div class="grid">
<div class="tile"><small data-i18n="theme"></small><b id="b-theme">–</b></div>
<div class="tile"><small data-i18n="form"></small><b id="b-form">–</b></div>
<div class="tile"><small data-i18n="constraint"></small><b id="b-constraint">–</b></div>
<div class="tile"><small data-i18n="seed"></small><div class="big" id="b-seed">–</div><span id="b-target"></span></div>
</div>
<h3 data-i18n="materials"></h3><ul id="b-materials"></ul>
<h3 data-i18n="steps"></h3><ul id="b-steps"></ul></section>
<section class="card"><h2 data-i18n="verse_title"></h2>
<div class="grid">
<div class="tile"><small data-i18n="scheme"></small><div class="big" id="v-scheme">–</div></div>
<div class="tile"><small data-i18n="rhythm"></small><div class="big" id="v-rhythm">–</div></div>
<div class="tile"><small data-i18n="mean_syll"></small><div class="big" id="v-mean">–</div><span id="v-meter"></span></div>
</div><div id="v-lines"></div></section>
<section class="card"><h2 data-i18n="plan"></h2><div class="grid" id="plan"></div></section>
<section class="card"><h2 data-i18n="try_title"></h2><p class="note" data-i18n="tryhint"></p>
<label data-i18n="seed_label"></label><input type="number" id="seed" value="1339" min="0">
<label data-i18n="verses_label"></label><textarea id="verses"></textarea>
<br><button class="btn" id="run" data-i18n="generate"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Poetry Studio",subtitle:"A lambe-lambe poetry atelier: paste a seeded project brief on the wall, analyze your verses — syllables, rhyme scheme, rhythm — and follow the plan. Private and offline.",brief:"Project brief",theme:"Theme",form:"Form",constraint:"Creative constraint",materials:"Materials",steps:"First steps",seed:"seed",verses_target:"verses to write",days:"days",verse_title:"Verse analysis",scheme:"Rhyme scheme",rhythm:"Rhythm",mean_syll:"mean syllables / verse",meter:"Meter",short:"short verses",medium:"medium verses",long:"long verses",syllables:"syllables",words:"words",plan:"Project plan",gather:"Gather",draft:"Draft",make:"Make",share:"Share",chk_collect:"Collect images and words",chk_read_aloud:"Read references out loud",chk_pick_wall:"Pick the wall or venue",chk_first_draft:"Write the first draft",chk_constraint:"Apply the creative constraint",chk_rhyme_pass:"Rhyme and rhythm pass",chk_layout:"Layout in huge type",chk_print_test:"Print / paint a test poster",chk_tape:"Paste, tape and tools ready",chk_paste:"Paste the posters",chk_photo:"Photograph the result",chk_archive:"Archive drafts and photos",try_title:"Your turn at the wall",tryhint:"Pick a seed for a new brief and paste your verses, one per line. Everything is computed locally.",seed_label:"Seed",verses_label:"Verses (one per line)",generate:"Generate brief + analyze",limits:"Honest limits: syllable counts and rhyme detection are heuristics based on vowel groups and word endings — approximations, not phonetics. The demo poem and brief are fictional. Respect local rules about pasting posters.",ok:"Brief and analysis updated.",err:"Invalid seed or verses.",poster_word:"POETRY ON THE WALL",theme_0:"the city at dawn",theme_1:"rivers and bridges",theme_2:"grandmother's kitchen",theme_3:"trains that never arrive",theme_4:"the sea inside a room",theme_5:"letters never sent",theme_6:"night markets",theme_7:"a garden on the roof",form_0:"poster poem (lambe-lambe)",form_1:"sonnet, broken on purpose",form_2:"haiku chain",form_3:"spoken-word piece",form_4:"visual / concrete poem",form_5:"poetry postcards",constraint_0:"no letter 'e' anywhere",constraint_1:"every line ends with a color",constraint_2:"only questions, no answers",constraint_3:"each verse has exactly seven syllables",constraint_4:"write it backwards, then flip it",constraint_5:"one verb per verse",constraint_6:"borrow the last word of a stranger",constraint_7:"rhyme scheme AABB, no exceptions",material_0:"yellow poster paper",material_1:"wheat paste glue",material_2:"black marker, thick tip",material_3:"recycled cardboard",material_4:"stencil letters",material_5:"old newspaper pages",material_6:"masking tape",material_7:"watercolor wash",material_8:"typewriter ribbon",material_9:"chalk, white and yellow",step_0:"collect five images from the street",step_1:"read the draft out loud twice",step_2:"cut every third word, see what survives",step_3:"swap the first and last verse",step_4:"set the type huge, then bigger",step_5:"test one poster before the full run",step_6:"photograph the wall at three hours",step_7:"invite a stranger to add a verse"},
pt:{title:"Ateliê de Poesia",subtitle:"Um ateliê de poesia lambe-lambe: cole na parede um brief de projeto gerado por seed, analise seus versos — sílabas, esquema de rimas, ritmo — e siga o plano. Privado e offline.",brief:"Brief do projeto",theme:"Tema",form:"Forma",constraint:"Restrição criativa",materials:"Materiais",steps:"Primeiros passos",seed:"seed",verses_target:"versos para escrever",days:"dias",verse_title:"Análise dos versos",scheme:"Esquema de rimas",rhythm:"Ritmo",mean_syll:"sílabas médias / verso",meter:"Métrica",short:"versos curtos",medium:"versos médios",long:"versos longos",syllables:"sílabas",words:"palavras",plan:"Plano do projeto",gather:"Coletar",draft:"Rascunhar",make:"Produzir",share:"Compartilhar",chk_collect:"Coletar imagens e palavras",chk_read_aloud:"Ler referências em voz alta",chk_pick_wall:"Escolher o muro ou local",chk_first_draft:"Escrever o primeiro rascunho",chk_constraint:"Aplicar a restrição criativa",chk_rhyme_pass:"Passada de rima e ritmo",chk_layout:"Diagramação em tipografia enorme",chk_print_test:"Imprimir / pintar um cartaz de teste",chk_tape:"Cola, fita e ferramentas prontas",chk_paste:"Colar os cartazes",chk_photo:"Fotografar o resultado",chk_archive:"Arquivar rascunhos e fotos",try_title:"Sua vez no muro",tryhint:"Escolha uma seed para um novo brief e cole seus versos, um por linha. Tudo é calculado localmente.",seed_label:"Seed",verses_label:"Versos (um por linha)",generate:"Gerar brief + analisar",limits:"Limites honestos: a contagem de sílabas e a detecção de rimas são heurísticas baseadas em grupos de vogais e terminações de palavras — aproximações, não fonética. O poema e o brief da demo são fictícios. Respeite as regras locais sobre colagem de cartazes.",ok:"Brief e análise atualizados.",err:"Seed ou versos inválidos.",poster_word:"POESIA NO MURO",theme_0:"a cidade ao amanhecer",theme_1:"rios e pontes",theme_2:"a cozinha da avó",theme_3:"trens que nunca chegam",theme_4:"o mar dentro de um quarto",theme_5:"cartas nunca enviadas",theme_6:"feiras noturnas",theme_7:"um jardim no telhado",form_0:"poema-cartaz (lambe-lambe)",form_1:"soneto, quebrado de propósito",form_2:"corrente de haicais",form_3:"peça de spoken word",form_4:"poema visual / concreto",form_5:"cartões-postais poéticos",constraint_0:"sem a letra 'e' em lugar nenhum",constraint_1:"todo verso termina com uma cor",constraint_2:"só perguntas, sem respostas",constraint_3:"cada verso com exatamente sete sílabas",constraint_4:"escreva de trás para frente e vire",constraint_5:"um verbo por verso",constraint_6:"pegue emprestada a última palavra de um estranho",constraint_7:"esquema de rimas AABB, sem exceções",material_0:"papel cartaz amarelo",material_1:"cola de polvilho (lambe-lambe)",material_2:"marcador preto de ponta grossa",material_3:"papelão reciclado",material_4:"letras em estêncil",material_5:"páginas de jornal velho",material_6:"fita crepe",material_7:"aguada de aquarela",material_8:"fita de máquina de escrever",material_9:"giz branco e amarelo",step_0:"colete cinco imagens da rua",step_1:"leia o rascunho em voz alta duas vezes",step_2:"corte cada terceira palavra e veja o que sobra",step_3:"troque o primeiro e o último verso",step_4:"componha a tipografia enorme, depois maior",step_5:"teste um cartaz antes da tiragem completa",step_6:"fotografe o muro em três horários",step_7:"convide um estranho a acrescentar um verso"},
es:{title:"Taller de Poesía",subtitle:"Un taller de poesía lambe-lambe: pega en el muro un brief de proyecto generado por semilla, analiza tus versos — sílabas, esquema de rimas, ritmo — y sigue el plan. Privado y sin conexión.",brief:"Brief del proyecto",theme:"Tema",form:"Forma",constraint:"Restricción creativa",materials:"Materiales",steps:"Primeros pasos",seed:"semilla",verses_target:"versos por escribir",days:"días",verse_title:"Análisis de versos",scheme:"Esquema de rimas",rhythm:"Ritmo",mean_syll:"sílabas medias / verso",meter:"Métrica",short:"versos cortos",medium:"versos medios",long:"versos largos",syllables:"sílabas",words:"palabras",plan:"Plan del proyecto",gather:"Recoger",draft:"Borrador",make:"Producir",share:"Compartir",chk_collect:"Recoger imágenes y palabras",chk_read_aloud:"Leer referencias en voz alta",chk_pick_wall:"Elegir el muro o lugar",chk_first_draft:"Escribir el primer borrador",chk_constraint:"Aplicar la restricción creativa",chk_rhyme_pass:"Pasada de rima y ritmo",chk_layout:"Maquetación en tipografía enorme",chk_print_test:"Imprimir / pintar un cartel de prueba",chk_tape:"Engrudo, cinta y herramientas listas",chk_paste:"Pegar los carteles",chk_photo:"Fotografiar el resultado",chk_archive:"Archivar borradores y fotos",try_title:"Tu turno en el muro",tryhint:"Elige una semilla para un nuevo brief y pega tus versos, uno por línea. Todo se calcula localmente.",seed_label:"Semilla",verses_label:"Versos (uno por línea)",generate:"Generar brief + analizar",limits:"Límites honestos: el conteo de sílabas y la detección de rimas son heurísticas basadas en grupos de vocales y terminaciones de palabras — aproximaciones, no fonética. El poema y el brief de la demo son ficticios. Respeta las normas locales sobre pegar carteles.",ok:"Brief y análisis actualizados.",err:"Semilla o versos no válidos.",poster_word:"POESÍA EN EL MURO",theme_0:"la ciudad al amanecer",theme_1:"ríos y puentes",theme_2:"la cocina de la abuela",theme_3:"trenes que nunca llegan",theme_4:"el mar dentro de una habitación",theme_5:"cartas nunca enviadas",theme_6:"mercados nocturnos",theme_7:"un jardín en el tejado",form_0:"poema-cartel (lambe-lambe)",form_1:"soneto, roto a propósito",form_2:"cadena de haikus",form_3:"pieza de spoken word",form_4:"poema visual / concreto",form_5:"postales poéticas",constraint_0:"sin la letra 'e' en ninguna parte",constraint_1:"cada verso termina con un color",constraint_2:"solo preguntas, sin respuestas",constraint_3:"cada verso con exactamente siete sílabas",constraint_4:"escríbelo al revés y dale la vuelta",constraint_5:"un verbo por verso",constraint_6:"toma prestada la última palabra de un extraño",constraint_7:"esquema de rimas AABB, sin excepciones",material_0:"papel cartel amarillo",material_1:"engrudo para carteles",material_2:"rotulador negro de punta gruesa",material_3:"cartón reciclado",material_4:"letras en plantilla",material_5:"páginas de periódico viejo",material_6:"cinta de carrocero",material_7:"aguada de acuarela",material_8:"cinta de máquina de escribir",material_9:"tiza blanca y amarilla",step_0:"recoge cinco imágenes de la calle",step_1:"lee el borrador en voz alta dos veces",step_2:"corta cada tercera palabra y mira qué sobrevive",step_3:"intercambia el primer y el último verso",step_4:"compón la tipografía enorme, luego más grande",step_5:"prueba un cartel antes de la tirada completa",step_6:"fotografía el muro a tres horas",step_7:"invita a un extraño a añadir un verso"}};
let lang=localStorage.getItem("ara1339-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function esc(s){return s.replace(/&/g,"&amp;").replace(/</g,"&lt;");}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang],b=data.brief,v=data.verse;
 document.getElementById("poster-theme").textContent=t["theme_"+b.theme];
 document.getElementById("poster-form").textContent=t["form_"+b.form];
 document.getElementById("b-theme").textContent=t["theme_"+b.theme];
 document.getElementById("b-form").textContent=t["form_"+b.form];
 document.getElementById("b-constraint").textContent=t["constraint_"+b.constraint];
 document.getElementById("b-seed").textContent=data.seed;
 document.getElementById("b-target").textContent=b.verses_target+" "+t.verses_target+" · "+b.days+" "+t.days;
 document.getElementById("b-materials").innerHTML=b.materials.map(m=>"<li>"+esc(t["material_"+m])+"</li>").join("");
 document.getElementById("b-steps").innerHTML=b.steps.map(m=>"<li>"+esc(t["step_"+m])+"</li>").join("");
 document.getElementById("v-scheme").textContent=v.scheme;
 document.getElementById("v-rhythm").textContent=v.rhythm_score+"/100";
 document.getElementById("v-mean").textContent=v.mean_syllables;
 document.getElementById("v-meter").textContent=t.meter+": "+t[v.meter];
 const max=Math.max(...v.lines.map(l=>l.syllables),1);
 document.getElementById("v-lines").innerHTML=v.lines.map(l=>
  '<div class="verse"><span class="letter">'+l.rhyme+'</span><span class="txt">'+esc(l.text)+'</span><span class="bar"><i style="width:'+(l.syllables/max*100)+'%"></i></span><strong>'+l.syllables+" "+t.syllables+" · "+l.words+" "+t.words+"</strong></div>").join("");
 document.getElementById("plan").innerHTML=data.plan.map(st=>
  '<div class="tile stage"><small>'+esc(t[st.code])+" · "+st.days+" "+t.days+"</small>"+
  st.checklist.map(c=>'<label><input type="checkbox"> '+esc(t[c])+"</label>").join("")+"</div>").join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1339-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{
 const verses=document.getElementById("verses").value.split("\n").filter(x=>x.trim());
 const r=await fetch("/api/studio",{method:"POST",headers:{"Content-Type":"application/json"},
  body:JSON.stringify({seed:+document.getElementById("seed").value||0,verses})});
 if(!r.ok)throw 0; data=await r.json(); render();
 document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
document.getElementById("verses").value="we paste the poem on the wall\nand let the yellow letters call\nthe city reads it in the rain\nthen sings it back on the last train";
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
apply();
</script></body></html>
"#;
