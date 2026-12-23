slint::slint! {
    import { ScrollView, TextEdit, LineEdit } from "std-widgets.slint";

    component Label inherits Text {
        color: #f2f7ff;
        font-size: 16px;
        vertical-alignment: center;
        overflow: elide;
    }
    export global Help {
        pure callback describe(string) -> string;
        in-out property <string> current;
        in-out property <length> middle;
        in-out property <length> top;
        in-out property <length> bottom;
    }

    // Anchor to the control rather than tracking every pointer movement.
    component HintArea inherits TouchArea {
        in property <string> topic;
        mouse-cursor: pointer;
        property <string> hovered: self.has-hover && !self.pressed ? self.topic : "";
        changed hovered => {
            if (self.hovered == "") {
                if (Help.current == self.topic) { Help.current = ""; }
            } else {
                Help.current = self.hovered;
                Help.middle = self.absolute-position.x + self.width / 2;
                Help.top = self.absolute-position.y;
                Help.bottom = Help.top + self.height;
            }
        }
    }

    component Action inherits Rectangle {
        in property <string> title;
        in property <string> topic: title;
        in property <bool> accent: false;
        in property <bool> available: true;
        callback pressed();
        accessible-role: button;
        accessible-label: title;
        accessible-description: Help.describe(root.topic);
        accessible-action-default => { if (root.available) { root.pressed(); } }
        min-height: 40px;
        border-radius: 8px;
        border-width: 1px;
        border-color: keys.has-focus ? #ffffff : active.has-hover || root.accent ? #00e7fa : #344b60;
        background: active.pressed ? #075781 : active.has-hover ? #173b54 : #101e2c;
        opacity: available ? 1 : 0.5;
        Label { x: 0px; y: 0px; width: parent.width; height: parent.height; text: root.title; font-size: min(19px,max(13px,root.height * 0.35)); font-weight: 600; horizontal-alignment: center; }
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
        active := HintArea {
            topic: root.topic;
            mouse-cursor: root.available ? pointer : default;
            clicked => { if (root.available) { root.pressed(); } }
        }
    }
    component Stat inherits Rectangle {
        in property <string> label;
        in property <string> reading;
        in property <string> kind;
        in property <image> graph;
        background: #101e2d;
        border-radius: 10px;
        horizontal-stretch: 1;
        clip: true;
        property <length> inset: min(28px,self.width * 0.052);
        Label {
            x: root.inset; y: root.height * 0.08; width: root.width * 0.43; height: root.height * 0.24;
            text: root.label; font-weight: 700; color: #14e2fa; font-size: min(25px,root.width * 0.056);
        }
        Label {
            x: root.width * 0.41; y: root.height * 0.06; width: root.width - self.x - root.inset;
            height: root.height * 0.30; text: root.reading; horizontal-alignment: right;
            font-size: min(root.height * 0.20,root.width * 0.067); font-weight: 700;
        }
        Label {
            x: root.inset; y: root.height * 0.31; width: root.width - root.inset * 2; height: root.height * 0.21;
            text: root.kind; color: #b5c7d9; font-size: min(18px,max(12px,root.width * 0.038));
        }
        Image {
            x: root.inset; y: root.height * 0.57; width: root.width - 2 * root.inset; height: root.height * 0.33;
            source: root.graph; image-fit: fill;
        }
    }
    export struct DiskTile { left: float, top: float, wide: float, tall: float, caption: string }
    export component Dashboard inherits Window {
        title: "SaTzCore";
        background: #060e19;
        preferred-width: 1240px;
        preferred-height: 790px;
        min-width: 880px;
        min-height: 510px;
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
        property <length> bar: min(72px,max(48px,self.height * 0.071));
        property <length> side: min(246px,max(164px,self.width * 0.1513));
        property <length> gutter: min(30px,max(14px,self.width * 0.0158));
        property <length> step: min(76px,(self.height - self.bar - 48px) / 8.6);
        property <length> nav-start: min(48px,(self.height - self.bar) * 0.05);
        property <length> metrics: min(180px,max(98px,self.height * 0.162));
        property <length> controls: min(278px,self.height * 0.266);
        property <length> diameter: min(self.controls - 8px,(self.width - self.side) * 0.196);
        property <length> end-gap: min(40px,self.height * 0.034);
        property <length> gap: min(24px,self.height * 0.018);
        property <length> hero-h: self.height - self.bar - self.metrics - self.controls - self.end-gap - self.gap * 2;

        header := Rectangle {
            x: 0px; y: 0px; width: root.width; height: root.bar;
            background: #050b13;
            Image {
                x: root.gutter; y: root.bar * 0.06; width: root.bar * 4.83; height: root.bar * 0.88;
                source: root.art; source-clip-x: 26; source-clip-y: 4;
                source-clip-width: 348; source-clip-height: 64;
            }
            Label {
                x: root.bar * 5.4; y: 0px; height: parent.height;
                width: parent.width - self.x - root.gutter;
                text: root.status; horizontal-alignment: right; color: #9fd5e9; font-size: 14px;
            }
            Rectangle { x: 0px; y: parent.height - 1px; height: 1px; width: parent.width; background: #294258; }
        }
        rail := Rectangle {
            x: 0px; y: root.bar; width: root.side; height: root.height - root.bar;
            clip: true; background: #09131f;
            Rectangle { x: parent.width - 1px; y: 0px; height: parent.height; width: 1px; background: #18283a; }
            for item[i] in root.sections: Rectangle {
                x: 8px; y: root.nav-start + i * root.step; width: parent.width - 16px; height: root.step * 0.84;
                background: root.page == i ? #0a385b : hit.has-hover ? #112738 : transparent;
                border-radius: 6px;
                if root.page == i: Rectangle { x: 0px; y: 0px; height: parent.height; width: 3px; background: #00e6ff; }
                Image {
                    source: root.art; x: root.side * 0.09; y: (parent.height - self.height) / 2; width: root.side * 0.156; height: self.width;
                    source-clip-x: 31; source-clip-y: root.icon-y[i];
                    source-clip-width: 42; source-clip-height: 42;
                }
                Label { x: root.side * 0.316; y: 0px; width: parent.width - self.x - 3px; height: parent.height; text: item; font-size: root.side * 0.089; }
                accessible-role: button;
                accessible-label: item;
                accessible-description: Help.describe(item);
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
                hit := HintArea { topic: item; clicked => { root.navigate(i); } }
            }
            Label { x: 18px; width: parent.width - 22px; y: parent.height - 39px; height: 25px; text: "LOCAL    /    WINDOWS"; color: #85a9c4; font-size: 11px; }
        }
        content := Rectangle {
            x: root.side; y: root.bar; width: root.width - root.side; height: root.height - root.bar;
            clip: true;
            if root.page == 0: Rectangle {
                x: root.gutter; y: 0px; width: parent.width - 2 * root.gutter; height: parent.height;
                hero := Rectangle {
                    x: 0px; y: 0px; width: parent.width; height: root.hero-h; clip: true;
                    Image {
                        x: parent.width * 0.458; y: 0px; width: parent.width - self.x; height: parent.height;
                        source: root.art; source-clip-x: 880; source-clip-y: 72;
                        source-clip-width: 706; source-clip-height: 425;
                        image-fit: contain;
                    }
                    Rectangle { x: parent.width * 0.45; y: 0px; width: parent.width * 0.12; height: parent.height; background: @linear-gradient(90deg,#060e19,transparent); }
                    profile-block := Rectangle {
                        x: 0px; y: 0px; width: min(parent.width * 0.478,745px); height: parent.height;
                        property <length> title-size: min(67px,min(self.width * 0.094,self.height * 0.154));
                        Label {
                            x: 0px; y: parent.height * 0.44 - profile-block.title-size * 1.25;
                            width: parent.width; height: profile-block.title-size * 0.55 + 6px;
                            text: "━━   SELECTED PROFILE"; color: #b1e7fb; letter-spacing: 2px; font-size: min(16px,max(11px,profile-block.title-size * 0.25));
                        }
                        Label {
                            x: 0px; y: parent.height * 0.44 - self.height / 2; width: parent.width; height: profile-block.title-size * 1.35;
                            text: root.profile; font-weight: 800; font-size: profile-block.title-size;
                        }
                        HorizontalLayout {
                            x: 0px; y: parent.height * 0.44 + profile-block.title-size * 1.14;
                            width: min(620px,parent.width - 8px); height: min(58px,max(40px,root.height * 0.055)); spacing: 10px;
                            Action { horizontal-stretch: 1; topic: root.gaming ? "Restore settings" : "Gaming Mode"; title: root.gaming ? "Gaming Mode    ON" : "Gaming Mode    OFF"; accent: root.gaming; pressed => { root.game(); } }
                            Action { horizontal-stretch: 1; topic: root.recording ? "Stop recording" : "Record session"; title: root.recording ? "■  Stop recording" : "◎  Record session"; accent: true; pressed => { root.capture(); } }
                        }
                    }
                }
                stats := HorizontalLayout {
                    x: 0px; y: root.hero-h + root.gap; width: parent.width; height: root.metrics; spacing: 3px;
                    Stat { label: root.thermal ? "GPU TEMP" : "CPU"; reading: root.thermal ? root.temperature : root.cpu; kind: root.thermal ? "Scale 0–110 °C" : root.processor; graph: root.cpu-plot; }
                    Stat { label: root.thermal ? "GPU CLOCK" : "GPU"; reading: root.thermal ? root.frequency : root.gpu; kind: root.thermal ? "Scale 0–3500 MHz" : root.card; graph: root.gpu-plot; }
                    Stat { label: root.thermal ? "VRAM" : "RAM"; reading: root.thermal ? root.vram : root.ram; kind: root.thermal ? "Graphics memory in use" : root.memory; graph: root.ram-plot; }
                }
                quick := Rectangle {
                    x: 0px; y: stats.y + stats.height + root.gap; height: root.controls; width: parent.width;
                    VerticalLayout {
                        x: 0px; y: 0px; width: parent.width - root.diameter - 2 * root.gutter; height: parent.height;
                        spacing: root.controls * 0.09; alignment: center;
                        Label { height: 27px; text: "━━   QUICK ACTIONS"; color: #a2f5ff; font-size: min(16px,max(12px,root.width * 0.01)); letter-spacing: 2px; }
                        HorizontalLayout {
                            height: min(122px,root.controls * 0.45); spacing: root.gutter * 0.66;
                            for name[i] in [root.gaming-shortcuts ? "RAM usage" : "Clean RAM",root.gaming-shortcuts ? "Load insights" : "Virus Scan",root.gaming-shortcuts ? "Trial results" : "Clean Junk"]: Rectangle {
                                border-radius: 12px; border-width: 1px; border-color: short-key.has-focus ? #ffffff : tap.has-hover ? #00f0ff : #42586c;
                                background: @linear-gradient(180deg,#152433,#0c1521);
                                horizontal-stretch: 1;
                                if !root.gaming-shortcuts: Image {
                                    x: max(parent.width * 0.1, parent.width / 2 - 117px); y: (parent.height - self.height) / 2;
                                    width: min(66px,parent.width * 0.217); height: self.width;
                                    source: root.art; source-clip-x: i == 0 ? 305 : i == 1 ? 612 : 936; source-clip-y: 793;
                                    source-clip-width: 69; source-clip-height: 69;
                                }
                                Label {
                                    x: root.gaming-shortcuts ? 0px : min(100px, parent.width * 0.325); y: 0px;
                                    width: parent.width - self.x; height: parent.height;
                                    horizontal-alignment: center; font-size: min(25px,parent.width * 0.082); text: name; font-weight: 700;
                                }
                                accessible-role: button;
                                accessible-label: name;
                                accessible-description: Help.describe(name);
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
                                tap := HintArea { topic: name; clicked => { root.execute(name); } }
                            }
                        }
                    }
                    Rectangle {
                        x: parent.width - root.diameter - root.gutter; y: parent.height * 0.12;
                        height: parent.height * 0.76; width: 1px; background: #426079;
                    }
                    Rectangle {
                        x: parent.width - self.width; y: (parent.height - self.height) / 2;
                        height: root.diameter; width: root.diameter; border-radius: self.height / 2;
                        border-width: 3px; border-color: boost-key.has-focus ? #ffffff : #00e9ed;
                        background: boost.has-hover ? #0a4763 : #081826;
                        Rectangle {
                            x: 7px; y: 7px; width: parent.width - 14px; height: parent.height - 14px;
                            border-radius: self.height / 2; border-color: #00e9ed; border-width: 1px;
                            Image {
                                x: parent.width * 0.36; y: parent.height * 0.13;
                                width: parent.width * 0.28; height: parent.height * 0.28;
                                source: root.art; source-clip-x: 1350; source-clip-y: 728; source-clip-width: 79; source-clip-height: 72; image-fit: contain;
                            }
                            for line[i] in ["Boost","My PC"]: Label {
                                x: 0px; y: parent.height * (0.445 + i * 0.163);
                                height: parent.height * 0.18; width: parent.width;
                                text: line; font-weight: 800; font-size: parent.height * 0.137; horizontal-alignment: center;
                            }
                        }
                        accessible-role: button;
                        accessible-label: "Boost My PC";
                        accessible-description: Help.describe("Boost My PC");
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
                        boost := HintArea { topic: "Boost My PC"; clicked => { root.execute("Boost My PC"); } }
                    }
                }
            }
            if root.page != 0: VerticalLayout {
                x: 0px; y: 0px; width: parent.width; height: parent.height;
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

        // A single non-interactive layer escapes the scrolled command list.
        property <string> pending: Help.current;
        out property <string> hint;
        changed pending => { root.hint = ""; }
        changed page => { Help.current = ""; root.hint = ""; }
        Timer {
            running: root.pending != "" && root.hint == "";
            interval: 400ms;
            triggered => { root.hint = Help.describe(root.pending); }
        }
        if root.hint != "": Rectangle {
            width: min(336px,root.width - 24px);
            height: explanation.preferred-height + 24px;
            x: clamp(Help.middle - self.width / 2,12px,root.width - self.width - 12px);
            y: clamp(Help.top > self.height + 20px ? Help.top - self.height - 8px : Help.bottom + 8px,
                     12px,root.height - self.height - 12px);
            background: #0b2235;
            border-radius: 8px;
            border-width: 1px;
            border-color: #14e2fa;
            explanation := Text {
                x: 14px; y: 12px; width: parent.width - 28px;
                text: root.hint; wrap: word-wrap;
                color: #f2f7ff; font-size: 15px;
            }
        }
    }
}
