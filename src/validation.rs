// Render verification runs inside the real Windows binary. No screenshots are uploaded.
use crate::ui::Dashboard;
use slint::ComponentHandle;
pub fn verify(ui:&Dashboard){
    let pixels=ui.window().take_snapshot().expect("native dashboard snapshot");
    let w=pixels.width() as usize;
    let h=pixels.height() as usize;
    assert!(w>=700 && h>=480,"Window unexpectedly small");
    let mut colors=[0usize;4];
    for (n,p) in pixels.as_bytes().chunks_exact(4).enumerate(){
        let x=n%w;
        let y=n/w;
        if p[0]<45 && p[1]<75 && p[2]<105{colors[0]+=1}
        if p[0]>175 && p[1]>175 && p[2]>175 {colors[1]+=1}
        if p[0]<100 && p[1]>120 && p[2]>175{
            if x>w/2 && y<h*6/10 {colors[2]+=1}
            if x>w*7/10 && y>h*65/100 {colors[3]+=1}
        }
    }
    assert!(colors[0]>w*h/3,"Missing dark canvas {colors:?}");
    assert!(colors[1]>100,"Missing dashboard labels {colors:?}");
    assert!(colors[2]>500,"Missing Speed S artwork {colors:?}");
    assert!(colors[3]>100,"Missing Boost control {colors:?}");
}
