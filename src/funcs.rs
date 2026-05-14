const WIN_EOL: &str = "\n";
const STD_EOL: &str = "\r\n";

use rand::Rng;
use rand::rngs::SmallRng;

fn fpath(p: Vec<&str>) -> String {
    let mut ret = String::new();
    let mut first = true;
    for s in p {
        if first {
            first = false;
            ret += &s;
        } else {
            ret += "/";
            ret += &s;
        }
    }
    ret
}

fn to_std_path(path: &str) -> String {
    path.replace(WIN_EOL,STD_EOL)
}

fn file_name(p: &str) -> &str{
    let i = p.rfind("/").unwrap()+1;
    &p[i..]
}

fn spawn(command: &str,args: &str,mode: i32) -> (channel::Receiver<String>,Child,String) {
    ddd!("launching|{} {}", command, args);
    l_spawn(command, args, mode)
}

fn w_stop(spaw: &mut Spawned) {
    let mut proc = process::Command::new(&"taskkill");
    let mut ncmd = proc.args(format!("/F /IM {} /T",spaw.baked_cmd).split(' '));
    let mut runner = ncmd.spawn().unwrap();
    runner.try_wait().unwrap();
    thread::sleep(Duration::from_millis(20));
    runner.wait().unwrap();

}

fn w_spawn(command: &str,args: &str,mode: i32) -> (channel::Receiver<String>,String) {
    let mut rng: rand::rngs::SmallRng = rand::make_rng();

    let md = format!("{:?}",md5::compute(rng.next_u64().to_be_bytes()));
    let bk = format!("{}.exe",md);
    fs::copy(fpath(vec!["misc","mpv.exe"]),fpath(vec!["temp",&bk])).unwrap();
    thread::sleep(Duration::from_millis(100));
    let file = fpath(vec!["temp",&format!("{}.bat",md)]);
    if fs::exists(&file).unwrap() {
        fs::remove_file(&file).unwrap();
    }
    let mut fi = fs::File::create_new(&file).unwrap();
    let cnt2 = format!("{} {}",fpath(vec!["temp",&bk]),args.replace("%","%%"));
    fi.write_all(format!("{}\n",cnt2).as_bytes()).unwrap();

    let (out_s,out_r) = smol::channel::unbounded::<String>();
    let mut proc = process::Command::new(&file);
    let mut ncmd = &mut proc;

    match mode {
        _ => {
            //    ncmd = ncmd.stdin(Stdio::piped());
            ncmd = ncmd.stdout(Stdio::piped());
        }
    }

    let mut child = ncmd.spawn().unwrap();
    //D!("spawned {:?} {:?}", command, args);
    if mode == 0 {
        let mut to = child.stdout.take();
        thread::spawn(move || {
            while to.is_none() {
                child.try_wait().unwrap_or_default();
                thread::sleep(Duration::from_millis(30));
            }
            let mut rd = BufReader::new(to.unwrap());
            loop {
                child.try_wait().unwrap_or_default();
                let mut buf = String::new();
                let o = rd.read_line(&mut buf).unwrap();
                if o > 0  {
                    buf = buf.trim().to_string();
                    // D!("stdout: {:?}", buf);
                    if buf.starts_with("Playing: ")  { out_s.send_blocking(buf).unwrap_or_default(); }
                }
                thread::sleep(Duration::from_millis(30));
            }
        });
    }

    thread::sleep(Duration::from_millis(50));
    (out_r,bk)
}

fn stop(spaw: &mut Spawned) {
    dd!("stopping|{}", spaw.baked_cmd);
    l_stop(spaw);
}

fn l_stop(spaw: &mut Spawned) {
    spaw.child.kill().unwrap();
}

fn l_spawn(command: &str,args: &str,mode: i32) -> (channel::Receiver<String>,Child,String) {
    //  D!("Spawning: {} {}", command, args);
    let (out_s,out_r) = smol::channel::unbounded::<String>();
    let mut proc = process::Command::new(&command);
    let mut ncmd = proc.args(args.split(' '));

    //let mut ncmd = proc.args(args.split(' '));
    //ncmd = ncmd.arg("-Command");
    //ncmd = ncmd.args(args.replace("%","%").split(' ').collect::<Vec<&str>>());
    //let aa = args.split(" ").collect::<Vec<&str>>();
    //for a in aa {
    //  ncmd = ncmd.arg(a);
    //}

    match mode {
        _ => {
            ncmd = ncmd.stderr(Stdio::piped());
            ncmd = ncmd.stdout(Stdio::piped());
        }
    }

    ddd!("launching|{:?} {:?}", command, args);
    let mut child = ncmd.spawn().unwrap();
    if mode == 0 {
        let to = child.stdout.take();
        thread::spawn(move || {
    //        while to.is_none() {
      //          thread::sleep(Duration::from_millis(50));
        //    }
            let mut rd = BufReader::new(to.unwrap());
            loop {
                let mut buf = String::new();
                let o = rd.read_line(&mut buf).unwrap();
                if o > 0  {
                    buf = buf.trim().to_string();
                    cd!(DBG0,"   !|{:?}", buf);
                    out_s.send_blocking(buf).unwrap_or_default();
                }

             thread::sleep(Duration::from_millis(20));
            }
        });
        let to = child.stderr.take();
        thread::spawn(move || {
            //        while to.is_none() {
            //          thread::sleep(Duration::from_millis(50));
            //    }
            let mut rd = BufReader::new(to.unwrap());
            loop {
                let mut buf = String::new();
                let o = rd.read_line(&mut buf).unwrap();
                if o > 0 {
                    buf = buf.trim().to_string();
                    cd!(DBG0,"stderr|{}", buf);
                }
                thread::sleep(Duration::from_millis(20));
            }
        });
    }
    while out_r.is_empty() {
        thread::sleep(Duration::from_millis(50));
    }
    thread::sleep(Duration::from_millis(50));
    (out_r,child,"".to_string())
}

fn fsize(e: DirEntry) -> usize {
    e.metadata().unwrap().len() as usize
}

fn file_copy(s: &str,d: &str) {
    fs::copy(s, d).unwrap();
}

fn is_dir(p: &str) -> bool {
    name_ext(file_name(p))==""
}

fn delete_all(p:&str) {
    for r in WalkDir::new(p.trim()).min_depth(1) {
        let o = r.ok();
        if o.is_some() {
            let e = o.unwrap();
            let fp = e.path().display().to_string();
            if is_dir(fp.as_str()) {
                delete_all(&fp);
            }
            //D!(format!("Deleting: {}",fp));
            fs::remove_file(fp.as_str()).unwrap_or_default();
        }
    }
}

fn walk_dir(p: &str, depth: usize, blacklist: &str) -> Vec<(String,usize)> {
   // D!("Walk: {}", p);
    let mut blist = blacklist.split(';').collect::<Vec<&str>>();
    let mut ret = vec![];
    /* let cf = format!("{}{}{}.txt",TEMP_DIR,PATH_SEP,Self::file_name(p));
     if fs::exists(&cf).unwrap() {
         let lines = Self::file_lines(&cf);
         for l in lines {
             let la = l.split("::").collect::<Vec<_>>();
             ret.push((la[1].to_string(), usize::from_str(la[0]).unwrap()));
         }
     } else {*/
    for r in WalkDir::new(p.trim()).min_depth(1).max_depth(depth) {
        let o = r.ok();
        if o.is_some() {
            let e = o.unwrap();
            let fp = e.path().display().to_string();
            let fpl = fp.to_lowercase();
            let sz = fsize(e);

            if !is_dir(fpl.as_str()) {
                let mut bfound = false;

                for b in blist.iter() {
                    if *b=="" { continue }

                    if fpl.contains(*b) {
                        bfound = true;
                        break;
                    }
                }
                if !bfound {
                    ret.push((fp.clone(), sz));
                }
            }
        }
        // }
        // Self::save_list(&cf,ret.iter().map(|s|format!("{}::{}",s.1,s.0)).collect());
    }
    ret
}

fn dir_dirs(p: &str, depth: usize) -> Vec<(String,usize)> {
    let mut ret = vec![];
    for r in WalkDir::new(p.trim()).min_depth(1).max_depth(depth) {
        let o = r.ok();
        if o.is_some() {
            let e = o.unwrap();
            let fp = e.path().display().to_string();
            let fpl = fp.to_lowercase();
            let sz = fsize(e);

            if is_dir(fpl.as_str()) {
                ret.push((fp.clone(), sz));
            }
        }
    }
    ret
}

fn walk_dirs(dirs: Vec<(String,usize)>, fpf: usize, blacklist: &str) -> Vec<(String,usize)> {
    let mut rng: rand::rngs::SmallRng = rand::make_rng();
    let mut ret = vec![];

    for d in dirs.iter() {
        rng.next_u64();
        let mut df = walk_dir(&d.0,usize::MAX,blacklist);
        df.shuffle(&mut rng);
        ret.append(&mut df.iter().take(fpf).map(|f|f.clone()).collect());
    }
    rng.next_u64();
    ret.shuffle(&mut rng);

    ret
}

fn name_ext(n: &str) -> String {
    let ln = n.to_lowercase();
    let i = ln.rfind('.').unwrap_or(n.len());
    ln[i..].to_string()
}

fn path_dir(path: &str, mut depth: usize) -> String {
    let mut np = path.to_string();
    while depth>0 {
        let i = to_std_path(&np).rfind('/').unwrap_or(0);
        np = np[0..i].to_string();
        depth -=1;
    }
    np
}

fn file_lines(file: &str) -> Vec<String> {
    let cnt = to_std_path(fs::read_to_string(file).unwrap().trim());
    cnt.split(STD_EOL).map(|s|s.to_string()).collect::<Vec<String>>()
}

fn save_list(file: &str,list: Vec<String>)  {
    if fs::exists(file).unwrap() {
        fs::remove_file(file).unwrap();
    }
    let mut fi = fs::File::create_new(file).unwrap();
    let len = list.len();
    for i in 0..len-1 {
        fi.write_all(format!("{}{}",list[i].trim(),STD_EOL).as_bytes()).unwrap()
    }
    fi.write_all(format!("{}",list[len-1].trim()).as_bytes()).unwrap()
}
