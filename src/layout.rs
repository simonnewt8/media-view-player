struct Layout {
    
}

impl Layout {
    fn build_args(count: usize, over: &str) -> Vec<(String, String)> {
        let mut ret = vec![];

        for i in 0..count {
            let (se, re) = smol::channel::unbounded::<String>();
            let mut oargs = String::new();
            let mut args = String::new();

            match count {
                1 => {
                    args += "--geometry=100%x100%+0%+0%";
                    oargs += "100% 100% 100% 40";
                }
                7 => {
                    if i > 2 {
                        let pi = i - 3;
                        let x = pi % 2;
                        let y = pi / 2;
                        args += &format!("--start=-135 --end=-10 --speed={} --geometry=25%x25%+{}%+{}%", over, 66 + x * 33, 66 + y * 33);
                        oargs += &format!("{}% {}% 25% 40", 50 + x * 25, 75 + y * 25);
                    } else {
                        let x = i % 2;
                        let y = i / 2;
                      //  if y == 1 {
                        //    args += &format!("--start=-135 --end=-10 --speed=1.5 --geometry=50%x50%+{}%+{}%", x * 100, y * 100);
                       // } else {
                        args += &format!("--start=120 --end=-10 --geometry=50%x50%+{}%+{}%", x * 100, y * 100);
                       // }
                        oargs += &format!("{}% {}% 50% 40", x * 50, 50 + y * 50);
                    }
                }
                10 => {
                    if i < 2 {
                        args += &format!("--start=120 --end=-10 --geometry=50%x50%+100%+{}%", i * 100);
                        oargs += &format!("50% {}% 50% 40", 50 + i * 50);
                    } else {
                        let pi = i - 2;
                        let x = pi % 2;
                        let y = pi / 2;
                        if x == 0 {
                            args += &format!("--start=-135 --end=-10 --speed=1.5 --geometry=25%x25%+{}%+{}%", x * 33, y * 33);
                        } else {
                            args += &format!("--start=-135 --end=-10 --geometry=25%x25%+{}%+{}%", x * 33, y * 33);
                        }
                        oargs += &format!("{}% {}% 25% 40", x * 25, 25 + y * 25);
                    }
                }
                5 => {
                    if i == 0 {
                        args += "--start=120 --end=-30 --geometry=85%x100%+100%+0% --video-zoom=+0.17";
                        oargs += "15% 1036 85% 40";
                    } else {
                        args += &format!("--start=-135 --end=-40 --speed=1.15 --geometry=15%x25%+0%+{}% --video-zoom=+0.25", (i-1) * 25);
                        oargs += &format!("0 {}% 15% 40", (i-1) * 25);
                    }
                }
                6 => {
                    if i < 2 {
                        args += &format!("--start=120 --end=-30 --geometry=50%x70%+{}%+100% --video-zoom=+0.17", i*100);
                        oargs += &format!("{}% 30% 50% 40", i*50);
                    } else {
                        args += &format!("--start=-135 --end=-40 --speed=1.15 --geometry=25%x25%+{}%+0% --video-zoom=+0.5", (i-2) * 33);
                        oargs += &format!("0 {} 15% 40", (i-2)*25);
                    }
                }
                _ => {
                    if i == 0 {
                        args += "--start=120 --end=-30 --geometry=66%x66%+100%+0%";
                        oargs += "34% 68% 66% 40";
                    } else if i < 4 {
                        args += &format!("--start=-135 --end=-40 --speed=1.5 --geometry=34%x33%+0%+{}%", (i - 1) * 50);
                        oargs += &format!("0 {}% 34% 40", i * 34);
                    } else {
                        args += &format!("--start=-135 --end=-40 --speed=1.5 --geometry=34%x33%+{}%+100%", (i - 3) * 50);
                        oargs += &format!("{}% 100% 34% 40", (i - 3) * 34);
                    }
                }
            }
            ret.push((oargs, args));
        }
        ret
    }
}
