#![cfg_attr(windows, windows_subsystem = "windows")]
mod actions;
mod help;
mod treemap;
mod checkup;
mod scanner;
mod job;
mod trials;
mod preferences;
mod insights;
mod vault;
mod maintenance;
mod validation;
mod timeline;
mod tweaks;
use preferences::Prefs;
mod bench;
mod counters;
mod files;
mod gpu;
mod power;
mod process;
mod storage;
mod system;
mod ui;

use ui::Dashboard;
use slint::{ComponentHandle,Timer,TimerMode,SharedPixelBuffer,Rgba8Pixel,Image};
use std::{rc::Rc,cell::RefCell,collections::VecDeque,time::{Duration,Instant}};

fn confirm(message:&str)->bool{
    use rfd::{MessageDialog,MessageDialogResult,MessageButtons};
    MessageDialog::new().set_title("SaTzCore • Review").set_description(message)
        .set_buttons(MessageButtons::YesNo).show()==MessageDialogResult::Yes
}
fn navigate(ui:&Dashboard,index:i32){
    let (intro,items)=actions::PAGES[index as usize];
    ui.set_tiles(Default::default());
    ui.set_page(index);
    ui.set_tools(Rc::new(slint::VecModel::from(items.iter().map(|s|slint::SharedString::from(*s)).collect::<Vec<_>>())).into());
    ui.set_heading("Overview".into());
    ui.set_report(intro.into());
    ui.set_argument("".into());
}
fn graph(samples:&VecDeque<f64>,index:usize)->Image{
    let mut pixels=SharedPixelBuffer::<Rgba8Pixel>::new(300,48);
    let bytes=pixels.make_mut_bytes();
    let color=[[0,144,255],[0,207,255],[0,240,218]][index];
    for (i,v) in samples.iter().enumerate(){
        let prev=if i==0{*v}else{samples[i-1]};
        for dx in 0..5 {
            let x=(60-samples.len()+i)*5+dx;
            let y=46-((prev+(*v-prev)*(dx+1) as f64/5.).clamp(0.,100.)*0.44) as usize;
            for j in y..48 {
                let k=(300*j+x)*4;
                bytes[k..k+3].copy_from_slice(&color);
                bytes[k+3]=if j<y+2 {255} else {((48-j)*110/(48-y)) as u8};
            }
        }
    }
    Image::from_rgba8(pixels)
}
#[derive(Default)]
struct Capture{
    cpu:satzcore::Session,
    gpu:satzcore::Session,
    peak:u64,
    samples:Vec<storage::Sample>,
    profile:String,
    start:Option<Instant>
}
impl Capture {
    fn summary(&self)->String{
        format!("{}s  •  CPU {}\nGPU {}\nPeak used RAM {:.2} GiB",self.start.map(|i|i.elapsed().as_secs()).unwrap_or(0),self.cpu.summary(),self.gpu.summary().replace("CPU","GPU"),self.peak as f64/1073741824.)
    }
}
fn finish(capture:&RefCell<Option<Capture>>)->String{
    if let Some(c)=capture.borrow_mut().take(){
        let text=format!("{}   •   {}\n{} samples retained (up to 12 hours)",c.profile,c.summary(),c.samples.len());
        if let Err(e)=storage::open().and_then(|mut db|storage::store_session(&mut db,&text,&c.samples)){return format!("Save failed: {e}\n{text}")}
        return text
    }
    "No active recording".into()
}
fn recover(ui:&Dashboard)->bool {
    match power::restore(){
        Ok(msg)=>{ui.set_gaming(false);ui.set_status(msg.into());true}
        Err(e)=>{ui.set_status(format!("Recovery needs attention: {e}").into());false}
    }
}
fn run()->Result<(),slint::PlatformError>{
    if std::env::args().any(|s|s=="--smoke-test"){
        std::panic::set_hook(Box::new(|ctx|{
            eprintln!("{ctx}");
            if let Some(log)=std::env::var_os("RUNNER_TEMP"){
                let file=std::path::PathBuf::from(log).join("SaTzCore-panic.txt");
                if let Ok(mut f)=std::fs::File::create_new(file){
                    use std::io::Write;
                    let _=writeln!(f,"{ctx}");
                }
            }
        }));
    }
    let exact=std::env::args().any(|s|s=="--smoke-test") && std::env::args().any(|s|s=="--layout-only");
    if exact{validation::setup_renderer();}
    let ui=Dashboard::new()?;
    ui.global::<ui::Help>().on_describe(|key| help::describe(key.as_str()).into());
    let artwork=image::load_from_memory(include_bytes!("../assets/dashboard.png")).expect("bundled artwork").into_rgba8();
    ui.set_art(Image::from_rgba8(SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(artwork.as_raw(),artwork.width(),artwork.height())));
    drop(artwork);
    if exact{
        ui.show()?;
        let scale=std::env::var("SLINT_SCALE_FACTOR").unwrap().parse().unwrap();
        ui.window().dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged{scale_factor:scale});
        ui.window().set_size(validation::size().unwrap());
        ui.set_cpu("12%".into());ui.set_gpu("8%".into());ui.set_ram("10.2 / 32 GiB".into());
        validation::verify(&ui);
        return ui.hide()
    }
    let gpu=Rc::new(gpu::Gpu::open());
    let mut sys=sysinfo::System::new();
    sys.refresh_cpu_all();
    ui.set_processor(sys.cpus().first().map(|c|c.brand()).unwrap_or("CPU").into());
    drop(sys);
    if let Some(g)=gpu.as_ref(){ui.set_card(g.name.as_str().into())}
    if recover(&ui){ui.set_status("Ready   •   Manual controls".into())}
    if !std::env::args().any(|s|s=="--smoke-test") && Prefs::load().is_ok_and(|p|p.get("updates")=="On launch"){
        let target=ui.as_weak();
        std::thread::spawn(move ||{
            if let Ok(message)=system::updates(){
                let _=target.upgrade_in_event_loop(move |ui|{
                    if ui.get_status().starts_with("Ready"){ui.set_status(message.into())}
                    else if ui.get_status().starts_with("Due") && message.starts_with("Latest stable"){ui.set_status(format!("{}   •   {}",message,ui.get_status()).into())}
                });
            }
        });
    }
    let prefs=Rc::new(RefCell::new(Prefs::load().unwrap_or_default()));
    ui.set_gaming_shortcuts(prefs.borrow().get("shortcuts")=="Gaming");
    ui.set_profile(prefs.borrow().get("profile").into());
    if prefs.borrow().get("reminders")=="On" && ui.get_status().starts_with("Ready"){
        if let Ok(db)=storage::open(){
            if let Ok(due)=preferences::due(&db){
                if !due.is_empty(){ui.set_status(format!("Due   •   {}",due.join("   /   ")).into())}
            }
        }
    }
    let monitor=Rc::new(RefCell::new(insights::Monitor::default()));
    let capture=Rc::new(RefCell::new(None::<Capture>));
    let weak=ui.as_weak();
    ui.on_navigate(move |i|{
        if let Some(ui)=weak.upgrade(){if !ui.get_busy(){navigate(&ui,i)}}
    });
    let weak=ui.as_weak();
    let game_options=prefs.clone();
    let game_recorded=Rc::new(std::cell::Cell::new(false));
    let auto=game_recorded.clone();
    ui.on_game(move ||{
        let Some(ui)=weak.upgrade() else{return};
        if ui.get_busy(){return}
        if !ui.get_gaming(){
            if let Ok(latest)=Prefs::load(){ui.set_profile(latest.get("profile").into());game_options.replace(latest);}
        }
        if ui.get_gaming(){
            if recover(&ui) && auto.replace(false) && ui.get_recording(){ui.invoke_capture()}
            return
        }
        if game_options.borrow().get("power")=="Keep current"{
            ui.set_gaming(true);ui.set_status("Gaming protection active   •   Power unchanged".into());
        } else if confirm("Temporarily use Windows High Performance? This can increase power use and heat. SaTzCore will restore the previous plan when you switch off or exit. No programs will be closed."){
            match power::enable(){
                Ok(())=>{ui.set_gaming(true);ui.set_status("Gaming Mode   •   High Performance plan verified".into())}
                Err(e)=>{ui.set_status(format!("Cannot enable Gaming Mode: {e}").into())}
            }
        }
        if ui.get_gaming() && !ui.get_recording() && game_options.borrow().get("record")=="Gaming session"{
            ui.invoke_capture();auto.set(true);
        }
    });
    let weak=ui.as_weak();
    let recorder=capture.clone();
    let rec_options=prefs.clone();
    ui.on_capture(move ||{
        let Some(ui)=weak.upgrade() else{return};
        if ui.get_busy(){return}
        if !ui.get_recording() && rec_options.borrow().get("record")=="Off"{
            ui.set_status("Recording disabled in Settings".into());return
        }
        if ui.get_recording(){
            game_recorded.set(false);
            ui.set_recording(false);
            let report=finish(&recorder);
            navigate(&ui,1);
            ui.set_heading("Session summary".into());
            ui.set_report(report.into());
            ui.set_status("Recording stopped".into());
        }else{
            recorder.replace(Some(Capture{profile:ui.get_profile().to_string(),start:Some(Instant::now()),..Default::default()}));
            ui.set_recording(true);
            ui.set_status("Recording CPU, GPU and RAM   •   No screen capture".into());
        }
    });
    let weak=ui.as_weak();
    let sensor=gpu.clone();
    let dirty=std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let editor=dirty.clone();
    let report_monitor=monitor.clone();
    ui.on_execute(move |label|{
        let Some(ui)=weak.upgrade() else{return};
        if ui.get_busy(){
            if label=="Stop task" && ui.get_scanning(){
                scanner::cancel();
                ui.set_status("Stopping task • close any open selection dialog".into());
            }
            return
        }
        let action=label.to_string();
        if ui.get_page()==0 {
            navigate(&ui,match action.as_str(){"Clean RAM"|"RAM usage"=>2,"Trial results"|"Load insights"=>1,"Virus Scan"=>3,"Clean Junk"=>4,_=>6});
        }
        if action!="Save report"{ui.set_tiles(Default::default())}
        ui.set_heading(label);
        if action=="Load insights"{ui.set_report(report_monitor.borrow().report().into());return}
        if (ui.get_gaming()||ui.get_recording()) && matches!(action.as_str(),"Profile settings"|"Recording mode"|"Import settings"|"Power behavior"|"Target FPS"|"Recovery"){
            ui.set_report("Switch off Gaming Mode and stop recording before changing profiles or running recovery.".into());return
        }
        if action=="Recovery"{recover(&ui);ui.set_report(ui.get_status());return}
        if action=="NVIDIA sensors"{
            ui.set_report(sensor.as_ref().as_ref().map(|g|g.details()).unwrap_or_else(||"NVIDIA sensor interface unavailable".into()).into());
            return
        }
        if ui.get_gaming() && (scanner::task(&action) || matches!(action.as_str(),"PC test"|"Game readiness"|"Storage treemap"|"App launch test"|"Driver candidates"|"Trial results"|"Memory growth"|"Boost My PC"|"Storage benchmark"|"Multi-core CPU"|"CPU benchmark"|"Trim SaTzCore"|"Memory benchmark"|"Local AI"|"Duplicate files")){
            ui.set_report("Turn off Gaming Mode before running this intensive task.".into());return
        }
        let gaming=ui.get_gaming();
        let arg=if action=="Save report"{ui.get_report()}else{ui.get_argument()}.to_string();
        scanner::reset();
        ui.set_scanning(scanner::task(&action));
        ui.set_busy(true);
        ui.set_status(if action=="Overhead test"{"Measuring SaTzCore for 10 seconds"}else if action=="Memory growth"{"Sampling process memory for 10 seconds"}else if action=="Save trial" || action.starts_with("Capture "){ "PresentMon   •   60-second frame capture" }else{"Working   •   Waiting for the selected task"}.into());
        ui.set_report("Collecting results…".into());
        let target=ui.as_weak();
        let changed=editor.clone();
        // The Slint callback reloads validated settings on the UI thread.

        std::thread::spawn(move ||{
            let mut tiles=Vec::new();
            let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||->system::Result<String>{
                if action=="Storage treemap"{
                    let root=rfd::FileDialog::new().pick_folder().ok_or("Canceled")?;
                    let (report,rects)=treemap::render(&root)?;
                    tiles=rects;
                    Ok(report)
                }else if action=="Save trial"{trials::save(&arg,gaming)}
                else{actions::run(&action,&arg)}
            })).unwrap_or_else(|_|Err("Task failed unexpectedly.".into()));
            let ok=result.is_ok();
            let mut message=result.unwrap_or_else(|e|format!("Task incomplete\n\n{e}"));
            if message.is_empty(){message="The provider returned no entries.".into()}
            if message.len()>65536{message=message.chars().take(32000).collect::<String>()+"\nOutput truncated."}
            let _=target.upgrade_in_event_loop(move |ui|{
                if !tiles.is_empty(){
                    let model=tiles.into_iter().map(|t|ui::DiskTile{left:t.x,top:t.y,wide:t.w,tall:t.h,caption:t.label.into()}).collect::<Vec<_>>();
                    ui.set_tiles(Rc::new(slint::VecModel::from(model)).into());
                }
                ui.set_status(if ok{"Task finished"}else{"Review details"}.into());
                changed.store(true,std::sync::atomic::Ordering::Release);
                ui.set_report(message.into());ui.set_scanning(false);ui.set_busy(false);
            });
        });
    });
    let weak=ui.as_weak();
    let active=capture.clone();
    ui.window().on_close_requested(move ||{
        if let Some(ui)=weak.upgrade(){
            if ui.get_busy(){ui.set_status("Finish the current operation or close its dialog first.".into());return slint::CloseRequestResponse::KeepWindowShown}
            if !recover(&ui) && !confirm("Recovery is incomplete. Leave the record for next launch and exit?"){return slint::CloseRequestResponse::KeepWindowShown}
            let message=finish(&active);
            if message.starts_with("Save failed"){rfd::MessageDialog::new().set_title("Session was not saved").set_description(&message).show();}
        }
        slint::CloseRequestResponse::HideWindow
    });
    let mut last=counters::read().0;
    let mut plots:[VecDeque<f64>;3]=Default::default();
    let weak=ui.as_weak();
    let timer=Timer::default();

    let mut previous_thermal=false;
    let mut spike_start=None::<Instant>;
    let mut last_spike=None::<Instant>;
    let mut last_read=Instant::now()-Duration::from_secs(6);
    timer.start(TimerMode::Repeated,Duration::from_secs(1),move ||{
        let Some(ui)=weak.upgrade() else{return};
        let hidden=ui.window().is_minimized();
        if dirty.swap(false,std::sync::atomic::Ordering::Acquire){
            if let Ok(db)=storage::read_only(){if let Ok(updated)=Prefs::from_db(&db){
                ui.set_gaming_shortcuts(updated.get("shortcuts")=="Gaming"); ui.set_profile(updated.get("profile").into()); prefs.replace(updated);
            }}

        }
        let poll=prefs.borrow().get("poll").parse::<u64>().unwrap_or(1);
        let period=if ui.get_recording(){1}else if hidden {poll.max(5)}else{poll};
        if last_read.elapsed()<Duration::from_millis(period*1000-100){return}
        last_read=Instant::now();
        let (times,mem)=counters::read();
        let cpu=last.zip(times).and_then(|(a,b)|satzcore::cpu(a,b));
        last=times;
        let card=gpu.as_ref().as_ref();
        let gpu=card.and_then(|g|g.usage());
        let display=|v:Option<f64>|v.map(|x|format!("{x:.0}%")).unwrap_or_else(||"—".into());
        ui.set_cpu(display(cpu).into());ui.set_gpu(display(gpu).into());
        if let Some((used,total))=mem{
            ui.set_ram(format!("{:.1} / {:.0} GiB",used as f64/1073741824.,total as f64/1073741824.).into());
            ui.set_memory(format!("{:.1} GiB available",(total-used) as f64/1073741824.).into());
        }else{ui.set_ram("—".into());ui.set_memory("Unavailable".into())}
        if monitor.borrow_mut().observe(cpu,gpu,mem,&prefs.borrow(),ui.get_gaming()||ui.get_busy()){
            match process::trim(false){Ok(_)=>ui.set_status("Sustained memory pressure   •   Trimmed SaTzCore only".into()),Err(_)=>ui.set_status("Memory pressure detected. Review running apps.".into())}
        }
        if !ui.get_busy() && prefs.borrow().get("record")=="Load spikes" {
            if !ui.get_recording() && last_spike.is_none_or(|t|t.elapsed().as_secs()>90) && (cpu.unwrap_or_default()>90. || gpu.unwrap_or_default()>95.){
                ui.invoke_capture();spike_start=Some(Instant::now());last_spike=spike_start;
            }else if spike_start.is_some_and(|t|t.elapsed().as_secs()>=30){
                if ui.get_recording(){ui.invoke_capture()}
                spike_start=None;
            }
        }else if !ui.get_recording(){spike_start=None;}
        if let Some(c)=capture.borrow_mut().as_mut(){
            if c.samples.len()<43200 {
                let elapsed=c.start.map(|t|t.elapsed().as_millis() as u64).unwrap_or(0);
                c.samples.push((elapsed,cpu,gpu,mem.map(|(used,_)|used>>20)));
            }
            if let Some(x)=cpu{c.cpu.push(x)}
            if let Some(x)=gpu{c.gpu.push(x)}
            if let Some((n,_))=mem{c.peak=c.peak.max(n)}
        }
        let thermal=prefs.borrow().get("charts")=="NVIDIA" && card.is_some();
        if thermal!=previous_thermal{
            for plot in &mut plots{plot.clear()}
            previous_thermal=thermal;
        }
        ui.set_thermal(thermal);
        let values=if thermal{
            if hidden || ui.get_page()!=0{return}
            let [temp,clock,used]=card.unwrap().thermal();
            ui.set_temperature(temp.map(|n|format!("{n:.0} °C")).unwrap_or_else(||"—".into()).into());
            ui.set_frequency(clock.map(|n|format!("{n:.0} MHz")).unwrap_or_else(||"—".into()).into());
            ui.set_vram(display(used).into());
            [temp.map(|n|n/1.1),clock.map(|n|n/35.),used]
        }else{[cpu,gpu,mem.map(|(u,t)|100.*u as f64/t as f64)]};
        for (i,v) in values.into_iter().enumerate(){
            let queue=&mut plots[i];
            if let Some(v)=v{
                if queue.len()>=60 {queue.pop_front();}
                queue.push_back(v);
            }else{queue.clear()}
            if !hidden && ui.get_page()==0 {
                let img=if prefs.borrow().get("charts")!="Hide"{graph(queue,i)}else{Image::default()};
                match i{0=>ui.set_cpu_plot(img),1=>ui.set_gpu_plot(img),_=>ui.set_ram_plot(img)}
            }
        }
    });
    if std::env::args().any(|a|a=="--smoke-test"){
        let weak=ui.as_weak();
        Timer::single_shot(Duration::from_secs(3),move ||{
            let ui=weak.upgrade().unwrap();
            validation::verify(&ui);
            assert!(ui.get_cpu().contains('%'));
            assert!(ui.get_ram().contains("GiB"));
            ui.invoke_capture();
            assert!(ui.get_recording());
            Timer::single_shot(Duration::from_secs(3),move ||{
            ui.invoke_capture();
            assert!(!ui.get_recording());
            let db=storage::read_only().unwrap();
            assert!(db.query_row("SELECT count(*) FROM measurements",[],|r|r.get::<_,i64>(0)).unwrap()>0);
            for i in 0..8{navigate(&ui,i);assert_eq!(ui.get_page(),i);}
            assert!(storage::history().unwrap().contains("session"));
            validation::trace_fixture();
            let readiness=checkup::report(false).unwrap();
            assert!(readiness.contains("OK • integrity") && readiness.contains("Windows   "));
            assert!(power::restore().is_ok());
            ui.hide().unwrap()
            });
        });
    }
    ui.run()
}
fn main()->Result<(),slint::PlatformError>{
    #[link(name="kernel32")]
    extern "system" {
        fn CreateMutexW(attrs:*mut std::ffi::c_void,own:i32,name:*const u16)->*mut std::ffi::c_void;
        fn GetLastError()->u32;
    }
    let name="Local\\SaTzCore.Desktop.1".encode_utf16().chain(Some(0)).collect::<Vec<_>>();
    // Keep the handle for process lifetime so another instance cannot undo this session.
    unsafe{
        let lock=CreateMutexW(std::ptr::null_mut(),0,name.as_ptr());
        if lock.is_null() || GetLastError()==183 {return Ok(())}
    }
    run()
}
