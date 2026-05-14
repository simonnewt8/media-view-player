include!("../../src-common/debug.rs");
slint::include_modules!();
include!("area.rs");

use std::collections::HashMap;
use std::fs::DirEntry;
use std::path::PathBuf;
use std::str::FromStr;
use std::thread;
use std::time::Duration;
use slint::{set_xdg_app_id, BackendSelector, Image, LogicalPosition, Model, ModelRc, PhysicalPosition, RenderingState, SharedString, VecModel};
use slint::platform::duration_until_next_timer_update;
use slint::private_unstable_api::re_exports::Path;
use smol::channel;
use rand::random;

const BAR_H:f32 = 36.0f32;
const SCREEN_W:f32  = 1920.0;
const SCREEN_H:f32 = 1080.0 - BAR_H;

pub enum Anchor {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Center
}

#[derive(Debug)]
pub struct Message {
    pub handle: String,
    pub key: String,
    pub args: Vec<String>
}

pub struct Ui {
    app: App,
    pub content: channel::Sender<Message>,
    pub events: channel::Receiver<Message>
}

impl Ui {
    pub fn new()->Self {
        let (content,listen) = channel::unbounded::<Message>();
        let (send,events) = channel::unbounded::<Message>();
        let app = App::new().unwrap();
        let aw = app.as_weak().unwrap();
        let tlisten = listen.clone();

        let mut cc = String::new();
        let mut cnt = vec![];
        let mut handle = String::new();
        let mut vis: i32 = 0;
        let mut w = 0.0;
        let mut h = 0.0;
        let mut x = 0.0;
        let mut y = 0.0;
        let mut render_started = false;
        let mut areas: HashMap<String,Area> = HashMap::new();

        if let Err(error) = app.window().set_rendering_notifier(move |state, graphics_api| {
            let rmsg = tlisten.try_recv();
            if rmsg.is_ok() {
                let msg = rmsg.unwrap();
                handle = msg.handle.clone();
                cc = msg.key.to_string();
                match msg.key.as_str() {
                    "posCP" => {
                        w = f32::from_str(&msg.args[2]).unwrap();
                        h = f32::from_str(&msg.args[3]).unwrap();
                        x = f32::from_str(&msg.args[0]).unwrap() - w/2.0;
                        y = f32::from_str(&msg.args[1]).unwrap() - h/2.0;
                    }
                    "posTL" => {
                        w = f32::from_str(&msg.args[2]).unwrap();
                        h = f32::from_str(&msg.args[3]).unwrap();
                        x = f32::from_str(&msg.args[0]).unwrap();
                        y = f32::from_str(&msg.args[1]).unwrap();
                    }
                    "posTR" => {
                        w = f32::from_str(&msg.args[2]).unwrap();
                        h = f32::from_str(&msg.args[3]).unwrap();
                        x = f32::from_str(&msg.args[0]).unwrap() - w;
                        y = f32::from_str(&msg.args[1]).unwrap();
                    }
                    "posBL" => {
                        w = f32::from_str(&msg.args[2]).unwrap();
                        h = f32::from_str(&msg.args[3]).unwrap();
                        x = f32::from_str(&msg.args[0]).unwrap();
                        y = f32::from_str(&msg.args[1]).unwrap() - h;
                    }
                    "posBR" => {
                        w = f32::from_str(&msg.args[2]).unwrap();
                        h = f32::from_str(&msg.args[3]).unwrap();
                        x = f32::from_str(&msg.args[0]).unwrap() - w;
                        y = f32::from_str(&msg.args[1]).unwrap() - h;
                    }
                    "vis" => {
                        if msg.args[0]=="true" {
                            vis = 1;
                        } else {
                            vis = -1;
                        }
                    }
                    _ => {
                        cnt = msg.args.clone();
                    }
                }
            }

            if handle!="" {
                if !areas.contains_key(&handle) {
                    areas.insert(handle.clone(), Area {
                        handle: handle.clone(),
                        win: Win::new().unwrap()
                    });
                    cd!(DBB0,"created: {}",handle);
                }
                let a = areas.get_mut(&handle).unwrap();
                if vis != 0 {
                    if vis == 1 {
                        a.win.show().unwrap();
                    } else {
                        a.win.hide().unwrap();
                    }
                    vis = 0;
                }
                if cnt.len() > 0 {
                    let mut v = vec![];
                    let mut tv = vec![];
                    if cc == "tools" {
                        for l in cnt.iter() {
                            let mut la = l.split('<');
                            let mut ta: Vec<i32> = vec![];
                            let ca = la.nth(0).unwrap().split('@').collect::<Vec<_>>();
                            if l.contains('<') {
                                ta = la.nth(0).unwrap().split('|').map(|s| i32::from_str(s).unwrap()).collect::<Vec<i32>>();
                            }
                            if ca.len() > 1 {
                                tv.push((SharedString::from(ca[0]), SharedString::from(ca[1]),ModelRc::new(VecModel::from(ta))));
                            } else {
                                tv.push((SharedString::from(ca[0]), SharedString::from(ca[0]),ModelRc::new(VecModel::from(ta))));
                            }
                        }
                    } else {
                        for l in cnt.iter() {
                            let ca = l.split('@').collect::<Vec<_>>();
                            if ca.len() > 1 {
                                v.push((SharedString::from(ca[0]), SharedString::from(ca[1])));
                            } else {
                                v.push((SharedString::from(ca[0]), SharedString::from(ca[0])));
                            }
                        }
                    }
                    let m = VecModel::from(v);
                    match cc.as_str() {
                        "btns" => {
                            a.win.set_btns(ModelRc::new(m));
                        }
                        "inps" => {
                            a.win.set_inps(ModelRc::new(m));
                        }
                        "tools" => {
                            let mt = VecModel::from(tv);
                            a.win.set_tools(ModelRc::new(mt));
                        }
                        "bkg" => {
                            let mut i = -1;
                            let mut v = vec![];
                            for c in cnt.iter() {
                                i+=1;
                                v.push((i/2,Image::load_from_path(&PathBuf::from_str(&c).unwrap()).unwrap(),i%2));
                            }
                            a.win.set_background_images(ModelRc::new(VecModel::from(v)));
                        }
                        _ => {}
                    }
                    cnt.clear();
                }
                if w != 0.0 {
                    let sf = a.win.window().scale_factor();
                    let sw = sf * w;
                    let sh = sf * h;
                    let mut sx = sf * x;
                    let mut sy = sf * y;

                    if (sx + sw) > SCREEN_W { sx = SCREEN_W - sw }
                    if (sy + sh) > SCREEN_H { sy = SCREEN_H - sh }
                    a.win.window().set_position(PhysicalPosition::new(
                        sx as i32, sy as i32
                    ));
                    a.win.set_window_width(sw);
                    a.win.set_window_height(sh);
                    a.win.show().unwrap();
                    a.win.set_window_on_top(true);

                    let wsend = send.clone();
                    let nh = handle.clone();

                    a.win.on_exe(move |c, p| {
                        wsend.send_blocking(Message { handle: nh.clone(),key: c.to_string(),args: vec![p.to_string()] }).unwrap();
                    });

                    let wsend = send.clone();
                    let nh = handle.clone();

                    a.win.on_pev(move |c,k,b, p| {
                        wsend.send_blocking(Message { handle: nh.clone(),key: c.to_string(), args: vec![p.to_string(),k.to_string(),b.to_string()] }).unwrap();
                    });

                    let wsend = send.clone();
                    let nh = handle.clone();

                    a.win.on_iev(move |c,v,p| {
                        wsend.send_blocking(Message { handle: nh.clone(),key: c.to_string(), args: vec![v.to_string(),p.to_string()] }).unwrap();
                    });
                    w = 0.0;
                }
                handle.clear();
            }
            thread::sleep(Duration::from_millis(33));
            aw.window().request_redraw();
            match state {
                RenderingState::BeforeRendering => {
                    render_started = true;
                }
                _ => {}
            }
        }) {
            match error {
                slint::SetRenderingNotifierError::Unsupported => eprintln!("This example requires the use of the GL backend. Please run with the environment variable SLINT_BACKEND=GL set."),
                _ => unreachable!()
            }
            std::process::exit(1);
        }
        Self {
            app,
            content,
            events
        }
    }

    pub fn context(&self) -> Context {
        Context {
            content: self.content.clone(),
            events: self.events.clone()
        }
    }

    pub fn run(&self) {
        self.app.run().expect("No run!");
    }
}

pub struct Context {
    pub content: channel::Sender<Message>,
    pub events: channel::Receiver<Message>
}

impl Context {
    pub fn content(&self,handle:&str,ty:&str,def: Vec<&str>) {
        self.content.send_blocking(Message {
            key: ty.to_string(),
            handle: handle.to_string(),
            args: def.iter().map(|s|s.to_string()).collect::<Vec<String>>()
        }).unwrap();
    }

    fn to_sx(v:&str) -> f32 {
        let sw = SCREEN_W / 100.0f32;
        if v.find('%').is_some() {
            ((sw * f32::from_str(&v[..v.len()-1]).unwrap()) as i32) as f32
        } else {
            (f32::from_str(&v[..v.len()]).unwrap() as i32) as f32
        }
    }

    fn to_sy(v:&str) -> f32 {
        let sh = SCREEN_H / 100.0f32;
        if v.find('%').is_some() {
            ((sh * f32::from_str(&*(v[..v.len() - 1].to_string())).unwrap()) as i32) as f32
        } else {
            (f32::from_str(&*(v[..v.len()].to_string())).unwrap() as i32) as f32
        }
    }

    pub fn visibility(&self, handle:&str, visible:bool) {
        cdd!(DBG0,"visibility|{}|{}",visible,handle);
        self.content.send_blocking(
            Message {
                key: "vis".to_string(),
                handle: handle.to_string(),
                args: vec![visible].iter().map(|v|v.to_string()).collect::<Vec<String>>()
            }
        ).unwrap();
    }

    pub fn pos(&self, handle:&str, anc: Anchor, x:&str, y:&str, w:&str, h:&str) {
        let mut key = "";
        match anc {
            Anchor::TopLeft => {
                key = "posTL";
            }
            Anchor::BottomLeft => {
                key = "posBL";
            }
            Anchor::TopRight => {
                key = "posTR";
            }
            Anchor::BottomRight => {
                key = "posBR";
            }
            _ => {
                key = "posCP";
            }
        }
        self.content.send_blocking(
            Message {
                key: key.to_string(),
                handle: handle.to_string(),
                args: vec![Self::to_sx(x),Self::to_sy(y),Self::to_sx(w),Self::to_sy(h)].iter().map(|v|v.to_string()).collect::<Vec<String>>()
            }
        ).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use crate::Anchor::Center;
    use super::*;

    #[test]
    fn it_works() {
        let mut ui = Ui::new();
        let ctx = ui.context();
        ctx.pos("test", Center,"0%","0%","50%","42");
        ctx.content("test","btn",vec!["All@all","Faves@faves"]);
        ui.run();
    }
}

