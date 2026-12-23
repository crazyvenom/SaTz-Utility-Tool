use crate::{maintenance,system::Result};
use std::path::Path;

#[derive(Debug)]
pub struct Tile{pub x:f32,pub y:f32,pub w:f32,pub h:f32,pub label:String}
fn split(rows:&[(String,u64)],x:f32,y:f32,w:f32,h:f32,tiles:&mut Vec<Tile>){
    let total=rows.iter().map(|r|r.1).sum::<u64>();
    if total==0{return}
    if rows.len()==1{
        tiles.push(Tile{x,y,w,h,label:rows[0].0.clone()});
        return
    }
    let mut cut=1;
    let mut left=rows[0].1;
    while cut<rows.len()-1 && left<total/2{
        let next=left+rows[cut].1;
        if next.abs_diff(total/2)>left.abs_diff(total/2){break}
        left=next;cut+=1;
    }
    let t=left as f32/total as f32;
    if w*2.5>=h{
        split(&rows[..cut],x,y,w*t,h,tiles);
        split(&rows[cut..],x+w*t,y,w*(1.-t),h,tiles);
    }else{
        split(&rows[..cut],x,y,w,h*t,tiles);
        split(&rows[cut..],x,y+h*t,w,h*(1.-t),tiles);
    }
}
pub fn render(root:&Path)->Result<(String,Vec<Tile>)>{
    crate::scanner::local(root)?;
    let (mut rows,report)=maintenance::inventory(root)?;
    rows.retain(|r|r.1>0);
    if rows.len()>12{
        let tail=rows.split_off(11);
        rows.push(("Other folders".into(),tail.iter().map(|r|r.1).sum()));
    }
    let mut tiles=vec![];
    split(&rows,0.,0.,1.,1.,&mut tiles);
    Ok((format!("Logical file size • hard links may be counted more than once.\n{report}"),tiles))
}
#[test] fn proportional(){
    let mut tiles=vec![];
    split(&[("A".into(),6),("B".into(),3),("C".into(),1)],0.,0.,1.,1.,&mut tiles);
    assert_eq!(tiles.len(),3);
    for (item,area) in tiles.iter().zip([0.6,0.3,0.1]){
        assert!((item.w*item.h-area).abs()<0.00001);
        assert!(item.x+item.w<=1.0001 && item.y+item.h<=1.0001)
    }
}
#[test] fn real_sizes(){
    let root=std::env::temp_dir().join(format!("satz-map-{}",std::process::id()));
    std::fs::create_dir(&root).unwrap();
    std::fs::create_dir(root.join("A")).unwrap();
    std::fs::write(root.join("A/large"),[1;300]).unwrap();
    std::fs::write(root.join("small"),[2;100]).unwrap();
    let (report,tiles)=render(&root).unwrap();
    assert_eq!(tiles.len(),2);
    assert!(report.contains("75.0%"));
    assert_eq!(tiles[0].label,"A");
    std::fs::remove_file(root.join("A/large")).unwrap();
    std::fs::remove_file(root.join("small")).unwrap();
    std::fs::remove_dir(root.join("A")).unwrap();
    std::fs::remove_dir(root).unwrap();
}
