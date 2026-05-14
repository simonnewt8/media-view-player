const DBB0: i64 = 1;
const DBG0: i64 = 2;

static mut CHANNEL_MASK: i64 = DBB0;

#[macro_export]
macro_rules! hm {
    () => {{
        let dur = std::time::SystemTime::now().duration_since(std::time::SystemTime::UNIX_EPOCH).unwrap();

        let time_scale = 3600.0*24.0*365.0*1000.0;
        let mut dur = dur.as_secs_f64() / time_scale;
        let mut idur = dur as i64;
        idur -= idur;

        let dayoy = idur / 365;
        idur -= dayoy;
        let hrs = idur / 3600;
        idur -= hrs;
        let mins = idur / 60;

        &format!("{}:{}",hrs,mins)
    }};
}

#[macro_export]
macro_rules! cd {
    ($ch:expr,$l:expr,$a01:expr) => { unsafe {
        if ($ch & CHANNEL_MASK) != 0 {
            let n = hm!();
            let fm = &format!($l,$a01);
            println!("#{}#    {}",n,fm);
        }
    } };
}

#[macro_export]
macro_rules! cdd {
    ($ch:expr,$l:expr,$a01:expr,$a02:expr) => { unsafe {
        if ($ch & CHANNEL_MASK) != 0 {
            let n = hm!();
            let fm = &format!($l,$a01,$a02);
            println!("#{}#    {}",n,fm);
        }
    } };
}

#[macro_export]
macro_rules! cddd {
    ($ch:expr,$l:expr,$a01:expr,$a02:expr,$a03:expr)  => { unsafe {
        if ($ch & CHANNEL_MASK) != 0 {
            let n = hm!();
            let fm = &format!($l,$a01,$a02,$a03);
            println!("#{}#    {}",n,fm);
        }
    } };
}

#[macro_export]
macro_rules! dd {
    ($l:expr,$a01:expr) => {
        let n = hm!();
        let fm = &format!($l,$a01);
        println!("#{}#    {}",n,fm);
    };
}

#[macro_export]
macro_rules! ddd {
    ($l:expr,$a01:expr,$a02:expr) => { //unsafe {
        //if ESX==0 {
        //  ESX = std::time::SystemTime::now().duration_since(std::time::SystemTime::UNIX_EPOCH).unwrap().as_millis();
        //}
        let n = hm!();
        let fm = &format!($l,$a01,$a02);
        println!("#{}#    {}",n,fm);
        //}
    };
}

#[macro_export]
macro_rules! dddd {
    ($l:expr,$a01:expr,$a02:expr,$a03:expr) => { //unsafe {
        let n = hm!();
        let fm = &format!($l,$a01,$a02,$a03);
        println!("#{}#    {}",n,fm);
    };
}
