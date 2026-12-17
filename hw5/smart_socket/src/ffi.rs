// Си ABI. Розетка отдаётся наружу как непрозрачный указатель,
// создаётся через smart_socket_new и удаляется через smart_socket_free.

use crate::SmartSocket;

#[unsafe(no_mangle)]
pub extern "C" fn smart_socket_new(on: bool, power: f32) -> *mut SmartSocket {
    Box::into_raw(Box::new(SmartSocket::new(on, power)))
}

/// # Safety
/// `socket` - указатель из `smart_socket_new` (или null), освобождать можно только один раз.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn smart_socket_free(socket: *mut SmartSocket) {
    if !socket.is_null() {
        drop(unsafe { Box::from_raw(socket) });
    }
}

/// # Safety
/// `socket` - живой указатель из `smart_socket_new` или null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn smart_socket_turn_on(socket: *mut SmartSocket) {
    if let Some(s) = unsafe { socket.as_mut() } {
        s.turn_on();
    }
}

/// # Safety
/// `socket` - живой указатель из `smart_socket_new` или null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn smart_socket_turn_off(socket: *mut SmartSocket) {
    if let Some(s) = unsafe { socket.as_mut() } {
        s.turn_off();
    }
}

/// # Safety
/// `socket` - живой указатель из `smart_socket_new` или null (тогда false).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn smart_socket_is_on(socket: *const SmartSocket) -> bool {
    match unsafe { socket.as_ref() } {
        Some(s) => s.is_on(),
        None => false,
    }
}

/// # Safety
/// `socket` - живой указатель из `smart_socket_new` или null (тогда 0).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn smart_socket_power(socket: *const SmartSocket) -> f32 {
    match unsafe { socket.as_ref() } {
        Some(s) => s.power(),
        None => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    #[test]
    fn c_api() {
        let s = smart_socket_new(false, 500.0);
        unsafe {
            assert!(!smart_socket_is_on(s));
            assert_eq!(smart_socket_power(s), 0.0);

            smart_socket_turn_on(s);
            assert!(smart_socket_is_on(s));
            assert_eq!(smart_socket_power(s), 500.0);

            smart_socket_turn_off(s);
            assert!(!smart_socket_is_on(s));

            smart_socket_free(s);
        }
    }

    #[test]
    fn null_is_ok() {
        unsafe {
            smart_socket_turn_on(ptr::null_mut());
            smart_socket_turn_off(ptr::null_mut());
            assert!(!smart_socket_is_on(ptr::null()));
            assert_eq!(smart_socket_power(ptr::null()), 0.0);
            smart_socket_free(ptr::null_mut());
        }
    }
}
