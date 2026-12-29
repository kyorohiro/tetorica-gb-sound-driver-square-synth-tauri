// SPDX-License-Identifier: BSD-3-Clause
use tauri::{WebviewUrl, WebviewWindowBuilder};

fn main() {
    let mut context = tauri::generate_context!();
    context.config_mut().app.windows.clear();
    tauri::Builder::default()
        .plugin(
            tauri::plugin::Builder::<tauri::Wry>::new("square-export")
                .js_init_script(include_str!("../../desktop/export.js"))
                .build(),
        )
        .setup(|app| {
            WebviewWindowBuilder::new(app, "probe", WebviewUrl::App("index.html".into()))
                .incognito(true)
                .visible(false)
                .initialization_script(r#"
                  window.addEventListener('load', async () => {
                    try {
                      if (typeof window.squareSaveExport !== 'function') throw Error('No export bridge');
                      const module = path => import(new URL(path, document.baseURI).href);
                      await module('./synth-square-gb-sd/app.js');
                      const ready = () => document.querySelector('#projectList [data-path="/index.js"]');
                      for (let n=0; n<100 && !ready(); n++)
                        await new Promise(resolve => setTimeout(resolve,50));
                      if (!ready()) throw Error('No starter project');
                      const {newProject,saveProject} = await module('./synth-square-gb-sd/project/files.js');
                      const {projectZip,importProject} = await module('./synth-square-gb-sd/project/archive.js');
                      const project = newProject('ffa');
                      const restored = await importProject(projectZip(project));
                      if (saveProject(restored)!==saveProject(project)) throw Error('ZIP roundtrip');
                      const worker = new Worker(new URL('./synth-square-gb-sd/analyzer/worker.js',document.baseURI),{type:'module'});
                      const bytes = new Uint8Array(114);
                      bytes.set([71,66,83,1,1,1,0,64,0,64,1,64,254,255]);
                      bytes.set([201,201],112); // INIT and PLAY immediately return.
                      const report = await new Promise((resolve,reject)=>{
                        worker.onmessage=e=>resolve(e.data);
                        worker.onerror=e=>reject(Error('GBS Worker '+e.message));
                        worker.postMessage({bytes,track:1,seconds:1});
                      });
                      worker.terminate();
                      if (!report.trace?.frames?.length) throw Error(report.error||'GBS Worker trace');
                      document.querySelector('[data-path="/sequences/01-field.seq"]').click();
                      for(let n=0;n<100&&!document.querySelector('#projectEditor .monaco-editor');n++)
                        await new Promise(resolve=>setTimeout(resolve,50));
                      if(!document.querySelector('#projectEditor .monaco-editor'))throw Error('Monaco');
                      const {default: load} = await module('./generated/gameboy_apu_wasm.js');
                      const {GameboyApuAudioEngine} = await module('./js/gameboyapuaudioengine.js');
                      const apu = await GameboyApuAudioEngine.create({moduleFactory:load});
                      apu.reset();
                      for (const [r,v] of [[22,128],[20,119],[21,17],[1,128],[2,144],[3,0],[4,134]])
                        apu.writeGameboyApu(r,v);
                      const pcm = apu.processChannelFrames(1024);
                      if (!pcm.some(v => Math.abs(v) > 0.0001)) throw Error('Silent test pulse');
                      apu.dispose();
                      document.title = 'Probe OK';
                    } catch (error) {
                      document.title = 'Probe failed ' + error;
                    }
                  });
                "#)
                .on_document_title_changed(|_, title| {
                    if title.starts_with("Probe ") {
                        println!("{title}");
                        std::process::exit(if title == "Probe OK" { 0 } else { 1 });
                    }
                })
                .build()?;
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(20));
                eprintln!("Probe timed out");
                std::process::exit(2);
            });
            Ok(())
        })
        .run(context)
        .expect("Could not start WebView probe");
}
