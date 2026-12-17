use std::env;
use std::ffi::c_void;
use std::path::PathBuf;
use std::process;

use libloading::Library;

type NewFn = unsafe extern "C" fn(bool, f32) -> *mut c_void;
type FreeFn = unsafe extern "C" fn(*mut c_void);
type SwitchFn = unsafe extern "C" fn(*mut c_void);
type IsOnFn = unsafe extern "C" fn(*const c_void) -> bool;
type PowerFn = unsafe extern "C" fn(*const c_void) -> f32;

// указатели на функции живут, пока жива библиотека, поэтому держим её рядом
struct SocketLib {
    _lib: Library,
    new: NewFn,
    free: FreeFn,
    turn_on: SwitchFn,
    turn_off: SwitchFn,
    is_on: IsOnFn,
    power: PowerFn,
}

impl SocketLib {
    fn load(path: &PathBuf) -> Result<Self, libloading::Error> {
        unsafe {
            let lib = Library::new(path)?;
            let new = *lib.get::<NewFn>(b"smart_socket_new")?;
            let free = *lib.get::<FreeFn>(b"smart_socket_free")?;
            let turn_on = *lib.get::<SwitchFn>(b"smart_socket_turn_on")?;
            let turn_off = *lib.get::<SwitchFn>(b"smart_socket_turn_off")?;
            let is_on = *lib.get::<IsOnFn>(b"smart_socket_is_on")?;
            let power = *lib.get::<PowerFn>(b"smart_socket_power")?;
            Ok(Self {
                _lib: lib,
                new,
                free,
                turn_on,
                turn_off,
                is_on,
                power,
            })
        }
    }

    fn print_state(&self, socket: *const c_void) {
        unsafe {
            let state = if (self.is_on)(socket) { "on" } else { "off" };
            println!("socket: {}, {:.0} W", state, (self.power)(socket));
        }
    }
}

// путь можно передать аргументом, иначе ищем библиотеку рядом с exe (target/debug)
fn lib_path() -> PathBuf {
    if let Some(path) = env::args().nth(1) {
        return PathBuf::from(path);
    }
    let exe = env::current_exe().unwrap();
    exe.parent()
        .unwrap()
        .join(libloading::library_filename("smart_socket"))
}

fn main() {
    let path = lib_path();
    println!("dynamic loading: {}", path.display());

    let lib = SocketLib::load(&path).unwrap_or_else(|e| {
        eprintln!("can't load library: {}", e);
        eprintln!("build the whole workspace first: cargo build");
        process::exit(1);
    });

    unsafe {
        let socket = (lib.new)(false, 60.0);
        lib.print_state(socket);

        (lib.turn_on)(socket);
        lib.print_state(socket);

        (lib.turn_off)(socket);
        lib.print_state(socket);

        (lib.free)(socket);
    }
}
