use std::process::ExitStatus;

struct Spawned {
    command: String,
    baked_cmd: String,
    args: String,
    out_r: channel::Receiver<String>,
    child: Child,
    mode: i32
}

impl Spawned {
    fn running(&mut self) -> bool {
        let es = self.child.try_wait();
        if es.is_ok() {
             let stat = es.unwrap();
             if stat.is_some() {
                 return !ExitStatus::success(&stat.unwrap());
             }
         }
        true
    }

    fn respawn(&mut self) {
        stop(self);
        let (out_r,child,bake) = spawn(&self.command, &self.args, self.mode);
        self.out_r = out_r;
        self.baked_cmd = bake;
        self.child = child;
    }

    fn new(command: &str,args: &str,mode:i32) -> Self {
        let (out_r, child, baked) = spawn(command, args, mode);
        Self {
            command: command.to_string(),
            args: args.to_string(),
            out_r,
            child,
            mode,
            baked_cmd: baked
        }
    }
}