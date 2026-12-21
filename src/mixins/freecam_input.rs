fn freecam_input(call: &::mod_api::__private::MovementInputCall<'_>) {
    // SAFETY: the fields are themselves `&mut` refs uniquely borrowed for this
    // call; `addr_of!` reads each field's address without a shared borrow, and
    // the 4 reconstituted &muts (distinct fields) live only for the call below,
    // ending before the target body resumes using `call` — no aliasing overlap.
    let forward = unsafe { &mut **(::std::ptr::addr_of!(call.forward) as *mut &mut f32) };
    let strafe = unsafe { &mut **(::std::ptr::addr_of!(call.strafe) as *mut &mut f32) };
    let jump = unsafe { &mut **(::std::ptr::addr_of!(call.jump) as *mut &mut bool) };
    let sneak = unsafe { &mut **(::std::ptr::addr_of!(call.sneak) as *mut &mut bool) };
    crate::game::redline::freecam_input(forward, strafe, jump, sneak);
}
