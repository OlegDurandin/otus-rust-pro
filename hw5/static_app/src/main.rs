use std::ffi::c_void;

// функции из libsmart_socket.a, линкуется в build.rs
unsafe extern "C" {
    fn smart_socket_new(on: bool, power: f32) -> *mut c_void;
    fn smart_socket_free(socket: *mut c_void);
    fn smart_socket_turn_on(socket: *mut c_void);
    fn smart_socket_turn_off(socket: *mut c_void);
    fn smart_socket_is_on(socket: *const c_void) -> bool;
    fn smart_socket_power(socket: *const c_void) -> f32;
}

fn print_state(socket: *const c_void) {
    unsafe {
        let state = if smart_socket_is_on(socket) {
            "on"
        } else {
            "off"
        };
        println!("socket: {}, {:.0} W", state, smart_socket_power(socket));
    }
}

fn main() {
    println!("static linking");
    unsafe {
        let socket = smart_socket_new(false, 1800.0);
        print_state(socket);

        smart_socket_turn_on(socket);
        print_state(socket);

        smart_socket_turn_off(socket);
        print_state(socket);

        smart_socket_free(socket);
    }
}
