use crate::sys::prelude::*;

mod recv_msg;

cfg_select! {
    io_uring => {
        mod iour;
        mod iour_fallback;
        #[cfg(fusion)]
        mod poll;
        mod fallback;
        mod_use![dispatch];
    }
    polling => {
        mod poll;
        mod_use![fallback];
    }
    stub => {
        mod stub;
        mod_use![fallback];
    }
    windows => {
        mod iocp;
        mod_use![fallback];
    }
    _ => {}
}
