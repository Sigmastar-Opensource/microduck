'use strict';
const assert = require('node:assert/strict');
const {test} = require('node:test');
const fs = require('node:fs');
const vm = require('node:vm');
const path = require('node:path');
const html = fs.readFileSync(path.join(__dirname,'../design/index.html'),'utf8');
const source = fs.readFileSync(path.join(__dirname,'../design/app.js'),'utf8');
const css = fs.readFileSync(path.join(__dirname,'../design/style.css'),'utf8');

function browser() {
  const elements = new Map(), sent = [], timers = new Map(); let timerId = 0, tick, socket;
  function element() { return {dataset:{},style:{},textContent:'',value:'',disabled:false,open:false,hidden:false,listeners:{},classList:{toggle(){}},setPointerCapture(){},querySelector(){return element();},append(){},replaceChildren(){},setAttribute(){},focus(){},addEventListener(name,fn){this.listeners[name]=fn;},showModal(){this.open=true;},close(){this.open=false;},getBoundingClientRect(){return {left:0,top:0,width:200,height:200};}}; }
  for (const [,id] of html.matchAll(/id="([^"]+)"/g)) elements.set('#'+id,element());
  const buttons = ['lb','rb','a','x','dpad_down'].map(key=>Object.assign(element(),{dataset:{binding:key}}));
  const document = {hidden:false,querySelector:s=>{assert(elements.has(s),s);return elements.get(s);},querySelectorAll:s=>s==='[data-binding]'?buttons:[],addEventListener(){}};
  class WebSocket { static OPEN=1; readyState=1; constructor(){socket=this;} send(text){sent.push(JSON.parse(text));} close(){} }
  const context = vm.createContext({document,window:{addEventListener(){}},WebSocket,location:{protocol:'http:',host:'robot'},setTimeout:fn=>{timers.set(++timerId,fn);return timerId;},clearTimeout:id=>timers.delete(id),setInterval:fn=>{tick=fn;}});
  vm.runInContext(source,context);
  // The page only builds its HUD bindings when it can create elements, which keeps the harness
  // out of that path; the joint table does need them, so they appear after the module has run.
  document.getElementById = s => { assert(elements.has('#'+s),s); return elements.get('#'+s); };
  document.createElement = () => element();
  document.createTextNode = text => ({textContent:text});
  vm.runInContext("client=1;owner=1;stateAvailable=true;driveMode='walk';",context);
  return {elements,buttons,sent,context,tick:()=>tick(),reply(result){const req=sent.findLast(v=>v.id); socket.onmessage({data:JSON.stringify({id:req.id,result})});},fireTimer(){const [id,fn]=[...timers].at(-1);timers.delete(id);fn();}};
}
const js = (b, expression) => JSON.parse(JSON.stringify(vm.runInContext(expression,b.context)));
const event = id => ({pointerId:id});

test('the consolidated page has one HUD and keeps telemetry above a servo-only data panel',()=>{
  for (const retired of ['page-status','page-servos','page-calibration','page-actions'])
    assert(!html.includes(`id="${retired}"`),retired);
  for (const id of ['metricVoltage','metricHz','metricTemperature','metricJoints'])
    assert.match(html,new RegExp(`<[^>]+id="${id}"[^>]*>`));
  assert(html.indexOf('class="hud-metrics"') < html.indexOf('id="metricVoltage"'));
  assert(html.indexOf('id="hudPanel"') < html.indexOf('id="jointRows"'));
  assert(!html.includes('id="overviewData"'));
  assert(!html.includes('id="jointChart"'));
  assert(!html.includes('id="hudJoints"'));
  assert(html.indexOf('aria-label="遥控与动作"') < html.indexOf('class="hud-actions"'));
  assert.equal((html.match(/class="action-button"/g) || []).length,6);
  assert.match(css,/\.mobile-driving \.skill-panel button[\s\S]*border-radius: 50%/);
  assert.match(css,/\.mobile-driving \.skill-panel \{[\s\S]*background: transparent/);
  assert.match(css,/\.mobile-driving \.stick-panel:first-child \{ left: clamp\(24px/);
});
test('servo init and policy enable use separate controls and RPC methods',async()=>{
  const b=browser();
  const init=b.elements.get('#init').onclick();
  assert.equal(b.sent.findLast(v=>v.id)?.method,'robot.init');
  b.reply({accepted:true}); await init;
  const enable=b.elements.get('#start').onclick();
  const request=b.sent.findLast(v=>v.id);
  assert.equal(request.method,'robot.enable');
  assert.deepEqual(request.params,{on:false,toggle:true});
  b.reply({accepted:true}); await enable;
  assert.equal(js(b,"policyEnabled"),true);
});

test('joystick mapping follows padd in walk, roller, head and body modes',()=>{
  const b=browser();
  assert.deepEqual(js(b,"sticks.left={x:.05,y:-1};sticks.right={x:.5,y:0};frame()"),[{vx:.3,vy:0,vyaw:-.75},null]);
  assert.deepEqual(js(b,"driveMode='roller';sticks.left={x:.8,y:1};frame()"),[{vx:-.5,vy:0,vyaw:-.15},null]);
  assert.deepEqual(js(b,"mode='head';sticks.left={x:1,y:-1};sticks.right={x:.5,y:-.5};frame()"),[{vx:0,vy:0,vyaw:0},{neck_pitch:1.25,head_pitch:-2.5,head_yaw:-2.5,head_roll:1.25}]);
  assert.deepEqual(js(b,"mode='body';sticks.left={x:0,y:1};sticks.right={x:0,y:0};frame()"),[{vx:0,vy:0,vyaw:0},{z:-.025,pitch:0,roll:0,active:true}]);
});
test('changing mode stops active browser movement and disables body pose on exit',()=>{
  const b=browser();
  vm.runInContext("sticks.left.y=-1;transmitFrame();changeMode('body')",b.context);
  assert(b.sent.some(v=>v.method==='robot.stop'));
  const count=b.sent.length;
  vm.runInContext("changeMode('head')",b.context);
  assert(b.sent.slice(count).some(v=>v.method==='robot.pose' && v.params.active===false));
  assert.equal(js(b,'mode'),'head');
});
test('both touch sticks track independent pointers and cancel to zero',()=>{
  const b=browser();
  const left=b.elements.get('#leftStick'), right=b.elements.get('#rightStick');
  left.onpointerdown({pointerId:1,clientX:100,clientY:42});
  right.onpointerdown({pointerId:2,clientX:158,clientY:100});
  assert.deepEqual(b.sent.at(-1).params,{vx:.3,vy:0,vyaw:-1.5});
  left.listeners.pointercancel(event(1));
  assert.deepEqual(b.sent.at(-1).params,{vx:0,vy:0,vyaw:-1.5});
  right.listeners.lostpointercapture(event(2));
  assert.deepEqual(b.sent.at(-1).params,{vx:0,vy:0,vyaw:0});
});
test('secondary mouse buttons cannot move or release torque',()=>{
  const b=browser();
  b.elements.get('#leftStick').onpointerdown({pointerId:1,button:2,clientX:100,clientY:42});
  const select=b.elements.get('#select');
  select.onpointerdown({pointerId:2,button:2});
  select.listeners.pointerup(event(2));
  assert.equal(b.sent.length,0);
});
test('reset cancels a held Select without releasing torque',()=>{
  const b=browser(), select=b.elements.get('#select');
  select.onpointerdown(event(1));
  vm.runInContext('resetInput()',b.context);
  select.listeners.pointerup(event(1));
  assert(!b.sent.some(v=>['robot.relax','robot.shutdown'].includes(v.method)));
});
test('device mode blocks touch movement and leaves a held joystick cleared',()=>{
  const b=browser(), stick=b.elements.get('#leftStick');
  stick.onpointerdown({pointerId:1,clientX:100,clientY:42});
  assert.equal(b.sent.at(-1).params.vx,.3);
  vm.runInContext('resetInput();deviceOpen=true',b.context);
  assert.equal(b.sent.at(-1).method,'robot.stop');
  const count=b.sent.length;
  stick.onpointerdown({pointerId:2,clientX:100,clientY:42});
  vm.runInContext('deviceOpen=false',b.context);
  stick.onpointermove({pointerId:1,clientX:100,clientY:42});
  assert.equal(b.sent.length,count);
});
test('a held gamepad stick must return to neutral after device mode',()=>{
  const b=browser();
  const pad={axes:[0,-1,0,0],buttons:[]};
  b.context.navigator={getGamepads:()=>[pad]};
  vm.runInContext("inputMode='gamepad';gamepadIndex=0;updateGamepad();",b.context);
  assert(b.sent.some(v=>v.method==='robot.move' && v.params.vx===.3));
  vm.runInContext('resetInput();deviceOpen=true;updateGamepad();deviceOpen=false;',b.context);
  const count=b.sent.length;
  b.tick();
  assert.equal(b.sent.length,count);
  pad.axes[1]=0;
  b.tick();
  pad.axes[1]=-1;
  b.tick();
  assert(b.sent.slice(count).some(v=>v.method==='robot.move' && v.params.vx===.3));
});
test('short Select releases torque; cancel does not',()=>{
  const b=browser(), button=b.elements.get('#select');
  button.onpointerdown(event(1)); button.listeners.pointerup(event(1));
  assert(b.sent.some(v=>v.method==='robot.relax'));
  const count=b.sent.length; button.onpointerdown(event(2)); button.listeners.pointercancel(event(2));
  assert(!b.sent.slice(count).some(v=>v.method==='robot.relax' || v.method==='robot.shutdown'));
});
test('holding Select shuts down without a second relax on release',()=>{
  const b=browser(), button=b.elements.get('#select');
  button.onpointerdown(event(1)); b.fireTimer(); button.listeners.pointerup(event(1));
  assert(b.sent.some(v=>v.method==='robot.shutdown'));
  assert(!b.sent.some(v=>v.method==='robot.relax'));
});
test('trigger release stops wheee and closes mouth',async()=>{
  const b=browser(), button=b.elements.get('#lt');
  button.onpointerdown(event(1)); b.reply({accepted:true}); await Promise.resolve(); await Promise.resolve();
  button.listeners.pointerup(event(1));
  assert(b.sent.some(v=>v.method==='robot.sound' && v.params.tag==='wheee' && v.params.hold===false));
  assert(b.sent.some(v=>v.method==='robot.mouth' && v.params.open===0));
});
test('opening the servo data panel pauses driving at once',()=>{
  const b=browser(), stick=b.elements.get('#leftStick');
  stick.onpointerdown({pointerId:1,clientX:100,clientY:42});
  assert.equal(b.sent.at(-1).params.vx,.3);
  vm.runInContext('setHudData(true)',b.context);
  assert.equal(b.sent.at(-1).method,'robot.stop');
  const quiet=b.sent.length;
  stick.onpointerdown({pointerId:2,clientX:100,clientY:42});
  for (let i=0;i<10;i++) b.tick();
  assert.deepEqual(b.sent.slice(quiet).map(v=>v.type||v.method),['heartbeat']);
  assert.equal(b.elements.get('#hudPanel').hidden,false);
  assert.equal(b.elements.get('#driveControls').inert,true);
});
test('a policy left running is stopped and flagged when the data panel opens',()=>{
  const b=browser();
  vm.runInContext('policyEnabled=true;renderControls()',b.context);
  assert.equal(b.elements.get('#policyRunning').hidden,false);
  vm.runInContext('setHudData(true)',b.context);
  assert(b.sent.some(v=>v.method==='robot.stop'));
  vm.runInContext('setHudData(false);policyEnabled=false;renderControls()',b.context);
  assert.equal(b.elements.get('#policyRunning').hidden,true);
  assert.equal(b.elements.get('#hudPanel').hidden,true);
  assert.equal(b.elements.get('#driveControls').inert,false);
  assert.equal(b.elements.get('#init').disabled,false);
  assert.equal(b.elements.get('#start').disabled,false);
});
test('the data panel is a full-screen sheet below the HUD',()=>{
  const responseSource = fs.readFileSync(path.join(__dirname,'../src/main.rs'),'utf8');
  assert.match(html,/<aside id="hudPanel"[^>]*role="dialog"[^>]*aria-modal="true"/);
  assert.match(html,/<aside id="devicePanel"[^>]*role="dialog"[^>]*aria-modal="true"/);
  assert.match(html,/<span[^>]*id="policyRunning"[^>]*hidden/);
  assert(html.indexOf('id="hudStop"') < html.indexOf('id="hudClose"'));
  assert.match(css,/\.mobile-driving \.mobile-data:not\(\[hidden\]\) \{[^}]*inset: var\(--hud-top\) 0/);
  assert.match(css,/\.mobile-driving \.mobile-data:not\(\[hidden\]\) \{[^}]*transform: none/);
  assert.match(css,/\.mobile-driving \.mobile-data:not\(\[hidden\]\) \{[^}]*z-index: 20/);
  assert.doesNotMatch(css,/#hudPanel \{[^}]*height: 82dvh/);
  assert.doesNotMatch(css,/--panel-block-gap/);
  assert.doesNotMatch(css,/--panel-inline-gap/);
  assert.match(css,/\.drawer-content \{[^}]*flex: 1 1 auto/);
  assert.match(css,/\.mobile-driving \.mobile-feedback \{[^}]*z-index: 30/);
  assert.match(css,/@media screen and \(orientation: landscape\) \{[\s\S]*\.mobile-data:not\(\[hidden\]\)[\s\S]*safe-area-inset-left/);
  assert.match(responseSource,/design\/index\.html/);
});
test('the servo table offers only columns the state reports',()=>{
  assert.doesNotMatch(html,/<th[^>]*>温度 °C<\/th>/);
  assert.doesNotMatch(html,/<th[^>]*>电压 V<\/th>/);
  assert.match(html,/<th data-col="velocity">速度 rad\/s<\/th>/);
  assert.match(css,/table-layout: fixed/);
  assert.doesNotMatch(css,/min-width: 880px/);
  assert.match(css,/#servoData thead th \{[^}]*position: sticky/);
  // A phone keeps every column; only a really narrow one gives up load.
  const phone = css.match(/@media screen and \(max-width: 470px\) \{([\s\S]*?)\n\}/)[1];
  assert.match(phone,/font-size: 10px/);
  assert.doesNotMatch(phone,/display: none/);
  const b=browser();
  vm.runInContext('renderJoints(true)',b.context);
  assert.equal(b.elements.get('#jointCount').textContent,'15 / 15 个关节');
});
test('roll retains an explicit confirmation',()=>{
  const b=browser(); vm.runInContext("runSkill('roulade',false)",b.context);
  assert.equal(b.elements.get('#confirmDialog').open,true);
  assert(!b.sent.some(v=>v.method==='robot.do'));
  b.elements.get('#acceptConfirm').onclick();
  assert(b.sent.some(v=>v.method==='robot.do' && v.params.skill==='roulade'));
});
