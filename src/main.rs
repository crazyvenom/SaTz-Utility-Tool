#![cfg_attr(windows, windows_subsystem = "windows")]
mod counters;
use slint::{ComponentHandle, Timer, TimerMode};
use std::{cell::RefCell, rc::Rc, time::Duration};
use satzcore::Session;

slint::slint! {
    import { Button } from "std-widgets.slint";
    component Metric inherits Rectangle {
        in property <string> label;
        in property <string> reading;
        background: #112131;
        border-radius: 10px;
        VerticalLayout {
            padding: 18px;
            Text { text: root.label; color: #16e3fb; font-size: 16px; }
            Text { text: root.reading; color: white; font-size: 22px; font-weight: 700; }
        }
    }
    export component Dashboard inherits Window {
        title: "SaTzCore | Development";
        background: #070f19;
        preferred-width: 960px;
        preferred-height: 520px;
        in property <string> cpu: "Sampling";
        in property <string> memory: "Sampling";
        in property <string> report: "Start a recording to measure CPU load.";
        in property <bool> capturing;
        callback record();
        VerticalLayout {
            padding: 32px;
            spacing: 18px;
            Text { text: "SaTzCore     /     Dashboard"; color: #19e8fc; font-size: 20px; }
            Text { text: "Maximum Gaming"; color: #f5faff; font-size: 38px; font-weight: 800; }
            Text { text: "Read-only build   •   System tuning is disabled"; color: #adc3d7; }
            HorizontalLayout {
                spacing: 14px;
                Metric { label: "CPU"; reading: root.cpu; }
                Metric { label: "GPU"; reading: "Unavailable"; }
                Metric { label: "RAM"; reading: root.memory; }
            }
            HorizontalLayout {
                spacing: 22px;
                Button {
                    text: root.capturing ? "Stop recording" : "Record CPU session";
                    clicked => { root.record(); }
                }
                Text { text: root.report; color: #e3f3ff; vertical-alignment: center; }
            }
            Text { text: "Local session only. Closing this window clears the summary."; color: #90a9c2; }
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let window = Dashboard::new()?;
    let active = Rc::new(RefCell::new(None::<Session>));
    let hook = active.clone();
    let weak = window.as_weak();
    window.on_record(move || {
        if let Some(ui) = weak.upgrade() {
            let mut slot = hook.borrow_mut();
            if let Some(done) = slot.take() {
                ui.set_report(done.summary().into());
            } else {
                *slot = Some(Session::default());
                ui.set_report("Waiting for samples".into());
            }
            ui.set_capturing(slot.is_some());
        }
    });
    let weak = window.as_weak();
    let mut prev = counters::read().0;
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_secs(1), move || {
        let Some(ui) = weak.upgrade() else { return };
        let (now, memory) = counters::read();
        let load = prev.zip(now).and_then(|(a,b)| satzcore::cpu(a,b));
        prev = now;
        ui.set_cpu(load.map(|x| format!("{x:.1}%")).unwrap_or_else(|| "Unavailable".into()).into());
        ui.set_memory(memory.unwrap_or_else(|| "Unavailable".into()).into());
        if let (Some(x), Some(s)) = (load, active.borrow_mut().as_mut()) {
            s.push(x);
            ui.set_report(s.summary().into());
        }
    });
    window.run()
}
