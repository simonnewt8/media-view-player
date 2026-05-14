use std::{thread, process, env};
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use std::str::FromStr;
use std::thread::scope;
use std::time::Duration;
use slinty::*;
use walkdir::WalkDir;
use serde::Deserialize;
use smol::{channel};
use std::process::Child;
use std::process::Stdio;
use rand::prelude::SliceRandom;
use walkdir::DirEntry;

const MAX_PLAYLIST_ENTRIES: usize = 100;

include!("../src-common/debug.rs");
include!("cache.rs");
include!("funcs.rs");
include!("config.rs");
include!("spawned.rs");
include!("feed.rs");
include!("layout.rs");
include!("meta.rs");

fn main() {
    scope(|s|{
        let cnf = Config::new(&fpath(vec!["app","config.json"]));
        let proto = cnf.ui["proto"].clone();
        let playerbin = cnf.player[&format!("{}-bin",proto)].clone();
        let playerargs = cnf.player[&format!("{}-args",proto)].clone();

        match cnf.app["cache-mode"].as_str() {
            "perm" => {}
            _ => {
                delete_all(&cnf.app["cache-path"]);
            }
        }
        delete_all(&cnf.app["temp-path"]);

        let ui = Ui::new();
        let ctx = ui.context();

        //ctx.pos("ovl", Anchor::TopLeft,"20%", "20%", "100%", "60%");
        ctx.pos("lm", Anchor::TopLeft,"0%", "0%", "20%", "40");
        ctx.pos("se", Anchor::Center,"50%", "20", "30%", "40");
        ctx.pos("mm", Anchor::TopRight,"100%", "0%", "20%", "40");
        ctx.content("se","inps",vec!["search"]);

        let mut ls = cnf.libs.keys().map(|k|k.as_str()).collect::<Vec<_>>().clone();
        ls.push("quit");
        ctx.content("mm","btns", ls);

        let ctx2 = ui.context();
        s.spawn(move || {
            let wpv = 4;
            let ws = fs::read_to_string(fpath(vec!["app","resources","random-words.txt"])).unwrap();
            let words = ws.trim().split(STD_EOL).collect::<Vec<_>>();

            let mut toload = cnf.player["default-lib"].clone();
            let mut mpath = String::new();
            let mut mname = String::new();
            let mut count = 0;
            let mut mpvs: Vec<Spawned> = vec![];
            let mut feeds = vec![];
            let mut lib = HashMap::new();

            loop {
                if toload!="" {
                    for m in mpvs.iter_mut() {
                        stop(m);
                    }
                    mpvs.clear();
                    feeds.clear();
                    lib = cnf.libs[&toload].clone();
                    mpath = lib["path"].clone();
                    mname = toload.clone();
                    count = usize::from_str(&lib["count"]).unwrap();


                    let mut lbs = vec![];
                    let m = fpath(vec!["app","lists",&format!("{}-",mname)]);;
                    for f in WalkDir::new(fpath(vec!["app","lists"])).min_depth(1).max_depth(1) {
                        let p = f.unwrap().path().display().to_string();
                        if p.starts_with(&m) {
                            let n = p[7+mname.len()..p.len()-4].to_string();
                            lbs.push(n.clone());
                        }
                    }
                    ctx2.content("lm","btns",lbs.iter().map(|s|s.as_str()).collect::<Vec<_>>());
                    lbs.sort();
                    let insts = Layout::build_args(count, &cnf.player["overdrive"]);
                    let mut idx = 0;
                    for i in insts.iter() {
                        let pa = i.0.split(" ").collect::<Vec<_>>();
                        ctx.pos(&format!("i{}",idx),Anchor::BottomLeft,pa[0],pa[1],pa[2],pa[3]);
                        idx += 1;
                        let plf = fpath(vec!["temp",&format!("playlist{}.txt",idx)]);
                        let mut fd = Feed::new(&cnf.blacklist["exts"],usize::from_str(&cnf.player["fpf"]).unwrap(),usize::from_str(&cnf.player["max-playlist-files"]).unwrap());
                        fd.gen_from(&mpath,&mname,&cnf.blacklist[&mname]);
                        fd.save(&plf);
                        feeds.push(fd);

                        let sp = Spawned::new(&playerbin, &format!("{} {} --playlist={}",&playerargs,&i.1,plf),0);
                        mpvs.push(sp);
                        ctx2.visibility(&format!("i{}",idx),true);
                    }
                    toload.clear();
                }

                let mut idx = 0;
                for idx in 0..count {
                    if !mpvs[idx].running() {
                        mpvs[idx].respawn();
                    } else {
                        let out = mpvs[idx].out_r.try_recv().ok();
                        if out.is_some() {
                            let o = out.unwrap_or_default().trim().to_string();
                            if o.starts_with("Playing: ") {
                                let s = lib["path"].len() + 10;
                                let fi = o.rfind('.').unwrap_or(0);
                                let mut n = o.clone();
                                if fi > s {
                                    n = o[s..fi].to_lowercase().replace(":", " ").replace("\\",  " | ").replace(".", " ").clone();
                                    while n.contains("||") || n.contains("  ") {
                                        n = n.replace("||", "|").replace("  ", " ").clone();
                                    }
                                }
                                if o.ends_with("/killme.mp4") {
                                    feeds[idx].gen_from(&mpath, &mname, &cnf.blacklist[&mname]);
                                    feeds[idx].save(&fpath(vec!["temp",&format!("playlist{}.txt",idx)]));
                                    mpvs[idx].respawn();
                                } else {
                                    let p = o[9..].to_string();

                                    if count > 1 {
                                        let mut nn = String::new();
                                        let digest = md5::compute(&p);
                                        let dgs = format!("{:x}", digest);
                                        let sec = dgs.len() / wpv;
                                        for i in 0..wpv-1 {
                                            nn += words[i32::from_str_radix(&dgs[i*sec..i*sec+4],16).unwrap() as usize % 1000];
                                            nn += " ";
                                        }

                                        ctx2.content(&format!("i{}", idx), "tools",vec![&format!("{}@{}<6|7|8|0|1|2",nn.trim(),p)]);
                                    } else {

                                        ctx2.content(&format!("i{}", idx), "tools",vec![&format!("{}@{}<0|1|2",n,p)]);
                                    }
                                }
                            }
                        }
                    }
                }
                let r = ctx2.events.try_recv().ok();
                if r.is_some() {
                    let em = r.unwrap();
                  //  D!("Ui message: {:?}",em);
                    if em.key=="clicked" {
                        if em.handle == "lm" {
                            for i in 0..count {
                                feeds[i].var = em.args[0].to_string();
                                feeds[i].gen_from(&mpath, &mname, &cnf.blacklist[&mname]);
                                feeds[i].save(&fpath(vec!["temp",&format!("playlist{}.txt", i)]));
                                mpvs[i].respawn();
                            }
                        } else if em.handle == "mm" {
                            if em.args[0] == "quit" {
                                for i in 0..count {
                                    stop(&mut mpvs[i]);
                                }
                                thread::sleep(Duration::from_millis(500));
                                process::exit(-1);
                            } else {
                                toload = em.args[0].clone();
                                for i in 0..count {
                                    ctx2.visibility(&format!("i{}", i), false);
                                }
                            }
                        } else {
                            match em.args[0].as_str() {
                                "0" => {
                                    let fil = fpath(vec!["lists",&format!("fav-{}.txt",mname)]);
                                    Feed::append_line(&fil, em.args[1].as_str());
                                }
                                "1" => {
                                    let fil = fpath(vec!["lists",&format!("ban-{}.txt",mname)]);
                                    Feed::append_line(&fil, em.args[1].as_str());
                                }
                                "2" => {
                                    let fil = fpath(vec!["lists",&format!("fav-{}.txt",mname)]);
                                    let i = usize::from_str(&em.handle[1..]).unwrap();
                                    file_copy(&fil, &fpath(vec!["temp",&format!("playlist{}.txt", i)]));
                                    mpvs[i].respawn();
                                }
                                "6" => {
                                    feeds[0].gen_with(&em.args[1].as_str());
                                    feeds[0].save(&fpath(vec!["temp",&format!("playlist{}.txt", 0)]));
                                    mpvs[0].respawn();
                                }
                                "7" => {
                                    feeds[1].gen_with(&em.args[1].as_str());
                                    feeds[1].save(&fpath(vec!["temp",&format!("playlist{}.txt", 1)]));
                                    mpvs[1].respawn();
                                }
                                "8" => {
                                    feeds[2].gen_with(&em.args[1].as_str());
                                    feeds[2].save(&fpath(vec!["temp",&format!("playlist{}.txt", 2)]));
                                    mpvs[2].respawn();
                                }
                                _ => {}
                            }
                        }
                    } else if em.key == "accepted" {
                        for i in 0..count {
                            feeds[i].gen_match(&em.args[0]);
                            feeds[i].save(&fpath(vec!["temp",&format!("playlist{}.txt", i)]));
                            mpvs[i].respawn();
                        }
                    }
                }
                thread::sleep(Duration::from_millis(50));
            }
        });
        ui.run();
    });
}
