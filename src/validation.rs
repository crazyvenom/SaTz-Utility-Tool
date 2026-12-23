// Check real native pixels, including the screenshot's 1920 x 1017 client.
use crate::ui::Dashboard;
use slint::ComponentHandle;
pub fn setup_renderer(){
    use slint::platform::{software_renderer::{MinimalSoftwareWindow,RepaintBufferType},Platform,WindowAdapter};
    use std::rc::Rc;
    struct Offscreen(Rc<MinimalSoftwareWindow>);
    impl Platform for Offscreen{
        fn create_window_adapter(&self)->Result<Rc<dyn WindowAdapter>,slint::PlatformError>{
            Ok(self.0.clone())
        }
    }
    let win=MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Offscreen(win))).expect("offscreen platform");
}
pub fn size()->Option<slint::PhysicalSize>{
    let value=std::env::var("SATZ_SMOKE_SIZE").ok()?;
    let (w,h)=value.split_once('x')?;
    Some(slint::PhysicalSize::new(w.parse().ok()?,h.parse().ok()?))
}
pub fn verify(ui:&Dashboard){
    let pixels=ui.window().take_snapshot().expect("native dashboard snapshot");
    let w=pixels.width() as usize;
    let h=pixels.height() as usize;
    if let Some(requested)=size(){
        assert!(w==requested.width as usize && h==requested.height as usize,"Got {w}x{h}, expected {requested:?}");
    }
    let k=ui.window().scale_factor() as f64;
    if let Ok(scale)=std::env::var("SLINT_SCALE_FACTOR"){
        assert!((k-scale.parse::<f64>().unwrap()).abs()<0.01,"Unexpected scale {k}");
    }
    // Only the CI fixture window is rendered. Never capture the Windows desktop.
    if size().is_some() && w==1920 && h==1017 && k==1. && std::env::var("GITHUB_ACTIONS").as_deref()==Ok("true"){
        ui.set_processor("CPU model".into());
        ui.set_card("Graphics adapter".into());
        ui.set_status("Layout test    •    Sample data".into());
        ui.set_cpu("12%".into()); ui.set_gpu("8%".into()); ui.set_ram("10.2 / 32 GiB".into()); ui.set_memory("21.8 GiB available".into());
        for i in 0..3{
            let series=(0..60).map(|n|24.+16.*((n as f64*0.47+i as f64).sin())+6.*(n as f64*1.82).cos()).collect();
            let image=crate::graph(&series,i);
            match i{0=>ui.set_cpu_plot(image),1=>ui.set_gpu_plot(image),_=>ui.set_ram_plot(image)}
        }
        let preview=ui.window().take_snapshot().unwrap();
        let dst=std::path::PathBuf::from(std::env::var_os("RUNNER_TEMP").unwrap()).join("Dashboard-example.png");
        image::save_buffer(dst,preview.as_bytes(),1920,1017,image::ColorType::Rgba8).unwrap();
    }
    let (width,height)=(w as f64/k,h as f64/k);
    let bar=(height*0.071).clamp(48.,72.);
    let side=(width*0.1513).clamp(164.,246.);
    let step=((height-bar-48.)/8.6).min(76.);
    let top=bar+((height-bar)*0.05).min(48.);
    let margin=(width*0.0158).clamp(14.,30.);
    let left=side+margin;
    let span=width-side-2.*margin;
    let band=(height*0.266).min(278.);
    let d=(band-8.).min((width-side)*0.196);
    let foot=height-(height*0.034).min(40.)-band;
    let metric=foot-(height*0.018).min(24.)-(height*0.162).clamp(98.,180.);
    let count=|x:f64,y:f64,a:f64,b:f64,cyan:bool|{
        let mut total=0;
        for row in ((y*k) as usize)..(((y+b)*k) as usize).min(h){
            for col in ((x*k) as usize)..(((x+a)*k) as usize).min(w){
                let at=(row*w+col)*4;
                let p=&pixels.as_bytes()[at..at+3];
                if if cyan{p[0]<110 && p[1]>125 && p[2]>175}else{p.iter().all(|v|*v>165)}{total+=1}
            }
        }
        total
    };
    assert!(count(0.,0.,bar*5.,bar,true)>100,"Wordmark outside header");
    assert!(count(5.,top,13.,step*0.85,true)>20,"Sidebar selection displaced");
    for i in 0..8{
        assert!(count(side*0.39,top+i as f64*step,side*0.58,step*0.84,false)>18,"Missing navigation label {i}");
    }
    assert!(count(left,bar,span*0.38,(metric-bar)*0.59,false)>180,"Profile not on left");
    assert!(count(left+span*0.58,bar,span*0.42,metric-bar,true)>450,"Missing right-side art");
    for i in 0..3{
        let x=left+i as f64*span/3.;
        assert!(count(x,metric,span/8.,height*0.052,true)>10,"Misaligned metric {i}");
        let item=(span-d-2.*margin)/3.;
        let start=left+item*i as f64;
        let cy=foot+band*0.545+13.5;
        assert!(count(start,cy-14.,item*0.46,28.,true)>15,"Missing shortcut icon {i}");
        assert!(count(start+item*0.35,cy-11.,item*0.61,22.,false)>18,"Shortcut text baseline {i}");
    }
    let x=width-margin-d;
    let y=foot+(band-d)/2.;
    for line in [0.445,0.608]{
        assert!(count(x+d*0.2,y+7.+(d-14.)*line,d*0.6,(d-14.)*0.155,false)>25,"Missing Boost line {line}");
    }
    if size().is_some() {
        use slint::platform::{update_timers_and_animations, WindowEvent};
        let pointer = |x:f64,y:f64| {
            ui.window().dispatch_event(WindowEvent::PointerMoved {
                position: slint::LogicalPosition::new(x as f32, y as f32),
            });
            update_timers_and_animations();
        };
        let cy=foot+band*0.545+13.5;
        for (px,py,name) in [
            (side/2.,top+step*0.4,"Dashboard"),
            (left+(span-d-2.*margin)/2.,cy,"Virus Scan"),
            (x+d/2.,y+d/2.,"Boost My PC"),
        ] {
            pointer(px,py);
            assert!(ui.get_hint().is_empty(),"Premature tip for {name}");
            std::thread::sleep(std::time::Duration::from_millis(470));
            update_timers_and_animations();
            assert_eq!(ui.get_hint().as_str(),crate::help::describe(name),"Hover {name}");
            let shown=ui.window().take_snapshot().unwrap();
            let border=shown.as_bytes().chunks_exact(4).filter(|p| p[..3]==[20,226,250]).count();
            assert!(border>200,"Tooltip border missing for {name}");
            assert_eq!(ui.get_page(),0);
        }
        pointer(2.,2.);
        assert!(ui.get_hint().is_empty(),"Tooltip left behind");
    }
}

// Fixtures are restricted to the isolated smoke-test profile.
pub fn trace_fixture(){
    assert!(std::env::args().any(|s|s=="--smoke-test"));
    let path=crate::storage::directory().join("synthetic.csv");
    let mut input=String::from("ProcessID,TimeInSeconds,MsBetweenPresents\n");
    for i in 0..1000{
        input+=&format!("42,{},{}\n",i as f64*0.0025,if i==777{25.0}else{2.5});
    }
    std::fs::write(&path,input).unwrap();
    let report=crate::files::analyze(&path,400.,&[(2000,Some(60.),None,Some(10240))]).unwrap();
    assert!(report.contains("1–2s   25.00 ms max") && report.contains("CPU 60%") && report.contains("First recorded baseline"));
    std::fs::remove_file(path).unwrap();
    let root=crate::storage::directory();
    let (report,tiles)=crate::treemap::render(&root).unwrap();
    assert!(!tiles.is_empty() && report.contains("Logical file size"));
}
