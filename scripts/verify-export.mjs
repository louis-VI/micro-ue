import { chromium } from '../web/node_modules/@playwright/test/index.mjs';
const browser=await chromium.launch({headless:true});const page=await browser.newPage({viewport:{width:1440,height:900}});const errors=[];page.on('pageerror',e=>errors.push(e.message));
try{await page.goto('http://127.0.0.1:4174');await page.locator('#game').waitFor();await page.locator('#boot').waitFor({state:'detached'});await page.waitForTimeout(500);await page.screenshot({path:'web/artifacts/exported-game.png'});if(errors.length)throw new Error(errors.join('\n'));console.log('PASS: exported static game booted without Axum; canvas rendered; no page errors');}finally{await browser.close();}

