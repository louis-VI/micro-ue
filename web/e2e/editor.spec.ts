import { test, expect } from '@playwright/test';
import { unzipSync, strFromU8 } from 'fflate';
import fs from 'node:fs';

test.beforeEach(async({page})=>{await page.goto('/');await expect(page.locator('.topbar')).toBeVisible();});
test('selects actors, paints terrain, places entities and persists across reload',async({page})=>{
  await page.screenshot({path:'artifacts/editor.png'});
  await page.locator('[data-entity="10"]').first().click();await expect(page.locator('.actor-title')).toContainText('Rifle Soldier');
  await page.locator('[data-tool="paint"]').click();await page.locator('[data-tile="hazard"]').click();const canvas=page.locator('#viewport');const box=await canvas.boundingBox();await page.mouse.click(box!.x+70,box!.y+70);
  const before=Number(await page.locator('#entity-count').textContent());await page.locator('[data-actor="soldier"]').click();await page.mouse.click(box!.x+box!.width*.5,box!.y+box!.height*.4);await expect(page.locator('#entity-count')).toHaveText(String(before+1));
  await page.locator('#save').click();await expect(page.locator('#toast')).toContainText('已保存');const saved=await page.evaluate(()=>localStorage.getItem('micro-ue.scene.v1'));expect(saved).toContain('hazard');
  await page.reload();await expect(page.locator('.topbar')).toBeVisible();const restored=await page.evaluate(()=>localStorage.getItem('micro-ue.scene.v1'));expect(restored).toBe(saved);
});
test('rejects malformed scene JSON',async({page})=>{await page.locator('#file-input').setInputFiles({name:'broken.json',mimeType:'application/json',buffer:Buffer.from('{"name":"broken"}')});await expect(page.locator('#toast')).toContainText('导入失败');await expect(page.locator('#toast')).toContainText('Invalid scene');});
test('plays, pauses, resumes and resets the actual WASM game',async({page})=>{
  const errors:string[]=[];page.on('pageerror',e=>errors.push(e.message));await page.locator('#play').click();await expect(page.locator('#play-modal')).toBeVisible();await page.keyboard.down('KeyD');await page.keyboard.down('KeyJ');await page.waitForTimeout(500);await page.keyboard.press('Space');await page.waitForTimeout(500);await page.keyboard.up('KeyD');await page.keyboard.up('KeyJ');await page.screenshot({path:'artifacts/gameplay.png'});
  await page.locator('#pause').click();await expect(page.locator('#pause')).toContainText('继续');await page.locator('#pause').click();await expect(page.locator('#pause')).toContainText('暂停');await page.locator('#restart').click();await page.locator('#close-play').click();await expect(page.locator('#play-modal')).toBeHidden();expect(errors).toEqual([]);
});
test('exports a self-contained static ZIP with embedded scene and WASM',async({page})=>{
  const downloadPromise=page.waitForEvent('download');await page.locator('#export').click();const download=await downloadPromise;expect(download.suggestedFilename()).toBe('steel-breakout.zip');const zipPath=await download.path();const bytes=fs.readFileSync(zipPath!);fs.mkdirSync('artifacts',{recursive:true});fs.writeFileSync('artifacts/steel-breakout.zip',bytes);const files=unzipSync(bytes);expect(Object.keys(files)).toEqual(expect.arrayContaining(['index.html','player.html','favicon.svg','wasm/micro_ue_wasm.js','wasm/micro_ue_wasm_bg.wasm']));expect(files['wasm/micro_ue_wasm_bg.wasm'].length).toBeGreaterThan(10000);expect(strFromU8(files['index.html'])).toContain('id="micro-ue-scene"');expect(strFromU8(files['index.html'])).toContain('Steel Breakout');
});
test('standalone player boots from the production page',async({page})=>{const errors:string[]=[];page.on('pageerror',e=>errors.push(e.message));await page.goto('/player.html');await expect(page.locator('#boot')).toHaveCount(0);await expect(page.locator('#game')).toBeVisible();await page.keyboard.down('KeyD');await page.waitForTimeout(350);await page.keyboard.up('KeyD');expect(errors).toEqual([]);});
