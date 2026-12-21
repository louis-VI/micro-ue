import { defineConfig } from '@playwright/test';
export default defineConfig({
  testDir:'./e2e',timeout:45_000,fullyParallel:false,workers:1,
  use:{baseURL:'http://127.0.0.1:4173',viewport:{width:1440,height:900},headless:true,screenshot:'only-on-failure'},
  webServer:{command:'cargo run -p micro-ue-server',cwd:'..',url:'http://127.0.0.1:4173/health',reuseExistingServer:true,timeout:120_000,env:{MICRO_UE_ADDR:'127.0.0.1:4173',PATH:`${process.env.USERPROFILE}\\.cargo\\bin;${process.env.PATH}`}},
});
