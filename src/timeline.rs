// PresentMon v1 TimeInSeconds is relative to the trace. The sample clock starts
// at process launch, so these are approximate one-second windows only.
use crate::storage::Sample;
use std::collections::BTreeMap;
#[derive(Default)]
pub struct Timeline {
    buckets:BTreeMap<u64,(usize,usize,f64)>,
    omitted:usize,
}
impl Timeline{
    pub fn add(&mut self,time:Option<&str>,ms:f64,target:f64){
        let Some(sec)=time.and_then(|v|v.trim().parse::<f64>().ok())
            .filter(|v|v.is_finite() && (0.0..=85.).contains(v)) else {self.omitted+=1;return};
        let bucket=self.buckets.entry(sec.floor() as u64).or_default();
        bucket.0+=1;
        bucket.1+=usize::from(ms>1000./target);
        bucket.2=bucket.2.max(ms);
    }
    pub fn report(&self,samples:&[Sample])->String{
        if self.buckets.is_empty() || samples.is_empty(){return "\nNo aligned load readings available.".into()}
        let mut rows=self.buckets.iter().collect::<Vec<_>>();
        rows.sort_by(|a,b|b.1.2.total_cmp(&a.1.2));
        let mut report=format!("\n\nSlowest seconds by maximum frame interval\nApproximate alignment from tool launch. Trace startup may shift timestamps. {} intervals lack usable time. System load alone cannot establish cause.\n",self.omitted);
        for (&sec,&(count,late,peak)) in rows.into_iter().take(5){
            let end=(sec+1)*1000;
            let nearest=samples.iter().min_by_key(|s|s.0.abs_diff(end)).filter(|s|s.0.abs_diff(end)<=600);
            report+=&format!("\n{sec}–{}s   {peak:.2} ms max   {late}/{count} over budget",sec+1);
            if let Some((t,cpu,gpu,ram))=nearest{
                let pct=|n:Option<f64>|n.map(|v|format!("{v:.0}%")).unwrap_or_else(||"unavailable".into());
                let used=ram.map(|v|format!("{:.1} GiB",v as f64/1024.)).unwrap_or_else(||"unavailable".into());
                report+=&format!("\nAt {t} ms   CPU {}   GPU {}   RAM {used}\n",pct(*cpu),pct(*gpu))
            }else{report+="\nLoad unavailable\n"}
        }
        report
    }
}
#[test] fn slow_windows(){
    let mut t=Timeline::default();
    t.add(Some("0.10"),2.5,400.);
    t.add(Some("0.20"),5.,400.);
    t.add(Some("3.05"),17.,400.);
    t.add(Some("NaN"),100.,400.);
    let s=t.report(&[(1001,Some(45.),None,Some(10240))]);
    assert!(s.find("17.00 ms").unwrap()<s.find("5.00 ms").unwrap());
    assert!(s.contains("1/2 over budget") && s.contains("CPU 45%") && s.contains("GPU unavailable") && s.contains("Load unavailable"));
    assert!(!s.contains("100.00 ms"));
}
