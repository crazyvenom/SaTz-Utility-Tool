slint::slint! {
    import { ScrollView, TextEdit, LineEdit } from "std-widgets.slint";

    component Label inherits Text {
        color: #f2f7ff;
        font-size: 16px;
        vertical-alignment: center;
        overflow: elide;
    }
    component Action inherits Rectangle {
        in property <string> title;
        in property <bool> accent: false;
        in property <bool> available: true;
        callback pressed();
        accessible-role: button;
        accessible-label: title;
        accessible-action-default => { if (root.available) { root.pressed(); } }
        min-height: 40px;
        border-radius: 8px;
        border-width: 1px;
        border-color: keys.has-focus ? #ffffff : active.has-hover || root.accent ? #00e7fa : #344b60;
        background: active.pressed ? #075781 : active.has-hover ? #173b54 : #101e2c;
        opacity: available ? 1 : 0.5;
        Label { text: root.title; font-size: 14px; font-weight: 600; horizontal-alignment: center; }
        keys := FocusScope {
            enabled: root.available;
            key-pressed(event) => {
                if (event.text == Key.Return || event.text == " ") {
                    if (!event.repeat) { root.pressed(); }
                    return accept;
                }
                return reject;
            }
        }
        active := TouchArea {
            enabled: root.available;
            mouse-cursor: pointer;
            clicked => { root.pressed(); }
        }
    }
    component Stat inherits Rectangle {
        in property <string> label;
        in property <string> reading;
        in property <string> kind;
        in property <image> graph;
        background: #101e2d;
        border-radius: 10px;
        VerticalLayout {
            padding: 14px;
            HorizontalLayout {
                height: 31px;
                Label { text: root.label; font-weight: 700; color: #14e2fa; }
                Label { text: root.reading; horizontal-alignment: right; font-size: 21px; font-weight: 700; }
            }
            Label { text: root.kind; height: 24px; color: #b5c7d9; font-size: 13px; }
            Image { source: root.graph; image-fit: fill; }
        }
    }
    export struct DiskTile { left: float, top: float, wide: float, tall: float, caption: string }
    export component Dashboard inherits Window {
        title: "SaTzCore";
        background: #060e19;
        preferred-width: 1240px;
        preferred-height: 790px;
        min-width: 970px;
        min-height: 650px;
        in property <string> profile: "Maximum Gaming";
        in property <string> cpu: "Sampling";
        in property <string> gpu: "—";
        in property <string> ram: "—";
        in property <string> processor;
        in property <string> card: "Unavailable";
        in property <string> memory;
        in property <image> cpu-plot;
        in property <image> gpu-plot;
        in property <image> ram-plot;
        in property <bool> thermal;
        in property <string> temperature;
        in property <string> frequency;
        in property <string> vram;
        in property <bool> gaming;
        in property <bool> recording;
        in property <bool> busy;
        in property <bool> scanning;
        in property <bool> gaming-shortcuts;
        in property <string> status: "Ready";
        in property <string> report;
        in property <string> heading;
        in property <[string]> tools;
        in property <[DiskTile]> tiles;
        in property <int> page;
        in-out property <string> argument;
        callback navigate(int);
        callback execute(string);
        callback game();
        callback capture();
        property <[string]> sections: ["Dashboard","Gaming","Processes","Security","Cleanup","Hardware","Tools","Settings"];
        property <[int]> icon-y: [131,204,273,343,410,478,548,617];
        in property <image> art;
        Rectangle {
            height: 56px;
            background: #050b13;
            Image {
                x: 18px; y: 4px; width: 267px; height: 47px;
                source: root.art; source-clip-x: 26; source-clip-y: 4;
                source-clip-width: 348; source-clip-height: 64;
            }
            Label {
                x: 310px; width: parent.width - 330px;
                text: root.status; horizontal-alignment: right; color: #9fd5e9; font-size: 14px;
            }
        }
        Rectangle {
            y: 56px; width: 187px; height: root.height - 56px;
            background: #09131f;
            for item[i] in root.sections: Rectangle {
                x: 7px; y: 22px + i * 55px; width: parent.width - 14px; height: 48px;
                background: root.page == i ? #0a385b : hit.has-hover ? #112738 : transparent;
                border-radius: 6px;
                if root.page == i: Rectangle { width: 3px; background: #00e6ff; }
                Image {
                    source: root.art; x: 12px; y: 10px; width: 28px; height: 28px;
                    source-clip-x: 31; source-clip-y: root.icon-y[i];
                    source-clip-width: 42; source-clip-height: 42;
                }
                Label { x: 50px; text: item; font-size: 16px; }
                accessible-role: button;
                accessible-label: item;
                accessible-action-default => { root.navigate(i); }
                border-color: nav-key.has-focus ? #ffffff : transparent;
                border-width: 1px;
                nav-key := FocusScope {
                    key-pressed(event) => {
                        if (event.text == Key.Return || event.text == " ") {
                            if (!event.repeat) { root.navigate(i); }
                            return accept;
                        }
                        return reject;
                    }
                }
                hit := TouchArea { mouse-cursor: pointer; clicked => { root.navigate(i); } }
            }
            Label { x: 18px; y: parent.height - 42px; height: 25px; text: "LOCAL    /    WINDOWS"; color: #85a9c4; font-size: 11px; }
        }
        Rectangle {
            x: 188px; y: 56px; width: root.width - 188px; height: root.height - 56px;
            if root.page == 0: VerticalLayout {
                padding-left: 20px; padding-right: 20px; padding-bottom: 22px;
                spacing: 14px;
                Rectangle {
                    vertical-stretch: 2;
                    Image {
                        x: parent.width * 0.44; width: parent.width * 0.56; height: parent.height;
                        source: root.art; source-clip-x: 880; source-clip-y: 72;
                        source-clip-width: 706; source-clip-height: 425;
                        image-fit: contain;
                    }
                    Rectangle { x: parent.width * 0.43; width: parent.width * 0.15; background: @linear-gradient(90deg,#060e19,transparent); }
                    VerticalLayout {
                        width: parent.width * 0.47;
                        alignment: center; spacing: 15px;
                        Label { height: 24px; text: "━━   SELECTED PROFILE"; color: #8ce9ff; letter-spacing: 2px; font-size: 12px; }
                        Label { height: 60px; text: root.profile; font-weight: 800; font-size: min(46px,root.width * 0.035); }
                        HorizontalLayout {
                            height: 46px; spacing: 10px;
                            Action { title: root.gaming ? "Gaming Mode    ON" : "Gaming Mode    OFF"; accent: root.gaming; pressed => { root.game(); } }
                            Action { title: root.recording ? "■  Stop recording" : "◎  Record session"; accent: true; pressed => { root.capture(); } }
                        }
                    }
                }
                HorizontalLayout {
                    height: 133px; spacing: 4px;
                    Stat { label: root.thermal ? "GPU TEMP" : "CPU"; reading: root.thermal ? root.temperature : root.cpu; kind: root.thermal ? "Scale 0–110 °C" : root.processor; graph: root.cpu-plot; }
                    Stat { label: root.thermal ? "GPU CLOCK" : "GPU"; reading: root.thermal ? root.frequency : root.gpu; kind: root.thermal ? "Scale 0–3500 MHz" : root.card; graph: root.gpu-plot; }
                    Stat { label: root.thermal ? "VRAM" : "RAM"; reading: root.thermal ? root.vram : root.ram; kind: root.thermal ? "Graphics memory in use" : root.memory; graph: root.ram-plot; }
                }
                HorizontalLayout {
                    height: min(194px, root.height * 0.23); spacing: 24px;
                    VerticalLayout {
                        spacing: 12px; alignment: center;
                        Label { height: 27px; text: "━━   QUICK ACTIONS"; color: #a2f5ff; font-size: 12px; letter-spacing: 2px; }
                        HorizontalLayout {
                            height: 86px; spacing: 12px;
                            for name[i] in [root.gaming-shortcuts ? "RAM usage" : "Clean RAM",root.gaming-shortcuts ? "Load insights" : "Virus Scan",root.gaming-shortcuts ? "Trial results" : "Clean Junk"]: Rectangle {
                                border-radius: 12px; border-width: 1px; border-color: short-key.has-focus ? #ffffff : tap.has-hover ? #00f0ff : #42586c;
                                background: @linear-gradient(180deg,#152433,#0c1521);
                                HorizontalLayout {
                                    alignment: center; spacing: 10px;
                                    if !root.gaming-shortcuts: Image {
                                        width: 40px; height: 40px;
                                        source: root.art; source-clip-x: i == 0 ? 305 : i == 1 ? 612 : 936; source-clip-y: 793;
                                        source-clip-width: 69; source-clip-height: 69;
                                    }
                                    Label { text: name; font-weight: 700; }
                                }
                                accessible-role: button;
                                accessible-label: name;
                                accessible-action-default => { root.execute(name); }
                                short-key := FocusScope {
                                    key-pressed(event) => {
                                        if (event.text == Key.Return || event.text == " ") {
                                            if (!event.repeat) { root.execute(name); }
                                            return accept;
                                        }
                                        return reject;
                                    }
                                }
                                tap := TouchArea { mouse-cursor: pointer; clicked => { root.execute(name); } }
                            }
                        }
                    }
                    Rectangle {
                        width: self.height; border-radius: self.height / 2;
                        border-width: 3px; border-color: boost-key.has-focus ? #ffffff : #00e9ed;
                        background: boost.has-hover ? #0a4763 : #081826;
                        Rectangle {
                            x: 7px; y: 7px; width: parent.width - 14px; height: parent.height - 14px;
                            border-radius: self.height / 2; border-color: #00e9ed; border-width: 1px;
                            VerticalLayout {
                                alignment: center;
                                Image { height: 36px; source: root.art; source-clip-x: 1350; source-clip-y: 728; source-clip-width: 79; source-clip-height: 72; image-fit: contain; }
                                Label { height: 62px; text: "Boost\nMy PC"; font-weight: 800; font-size: 23px; horizontal-alignment: center; }
                            }
                        }
                        accessible-role: button;
                        accessible-label: "Boost My PC";
                        accessible-action-default => { root.execute("Boost My PC"); }
                        boost-key := FocusScope {
                            key-pressed(event) => {
                                if (event.text == Key.Return || event.text == " ") {
                                    if (!event.repeat) { root.execute("Boost My PC"); }
                                    return accept;
                                }
                                return reject;
                            }
                        }
                        boost := TouchArea { mouse-cursor: pointer; clicked => { root.execute("Boost My PC"); } }
                    }
                }
            }
            if root.page != 0: VerticalLayout {
                padding: 20px; spacing: 12px;
                HorizontalLayout {
                    height: 48px;
                    Label { text: root.sections[root.page]; font-size: 29px; font-weight: 800; }
                    Action { width: 150px; title: "Dashboard"; pressed => { root.navigate(0); } }
                }
                HorizontalLayout {
                    spacing: 14px;
                    ScrollView {
                        width: 225px;
                        VerticalLayout {
                            spacing: 7px; alignment: start;
                            for item in root.tools: Action {
                                height: 44px;
                                title: item;
                                available: !root.busy;
                                pressed => { root.execute(item); }
                            }
                        }
                    }
                    VerticalLayout {
                        spacing: 12px;
                        Label { height: 32px; text: root.heading; color: #2aebff; font-size: 18px; }
                        LineEdit {
                            text <=> root.argument;
                            placeholder-text: root.page == 1 ? "Renderer PID • Save trial example 1234 A1" : root.page == 2 ? "Process ID for review" : root.page == 7 ? "Retention days or recovery ID" : root.page == 4 ? "Package ID list or recovery ID" : root.page == 6 ? "Question or package IDs" : "PID or recovery ID when requested";
                        }
                        if root.tiles.length > 0: Rectangle {
                            height: min(root.height * 0.26, 230px);
                            background: #061522;
                            for cell[i] in root.tiles: Rectangle {
                                x: parent.width * cell.left;
                                y: parent.height * cell.top;
                                width: parent.width * cell.wide;
                                height: parent.height * cell.tall;
                                clip: true;
                                border-width: 1px; border-color: #061522;
                                background: i == 0 || i == 4 || i == 8 ? #0759a8 : i == 1 || i == 5 || i == 9 ? #006c79 : i == 2 || i == 6 || i == 10 ? #154578 : #154956;
                                Label {
                                    visible: parent.width > 40px && parent.height > 20px;
                                    x: 6px; width: max(0px, parent.width - 12px);
                                    text: cell.caption; font-size: 13px; font-weight: 700;
                                }
                            }
                        }
                        TextEdit { text: root.report; read-only: true; wrap: word-wrap; }
                        HorizontalLayout {
                            height: 44px; spacing: 10px;
                            Action { title: root.scanning ? "Stop task" : "Save report"; available: root.scanning || !root.busy; pressed => { root.execute(root.scanning ? "Stop task" : "Save report"); } }
                            Action { title: root.recording ? "Stop recording" : "Record session"; pressed => { root.capture(); } }
                            Action { title: root.gaming ? "Restore settings" : "Gaming Mode"; pressed => { root.game(); } }
                        }
                    }
                }
            }
        }
    }
}
