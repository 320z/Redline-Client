// The detached camera's pose, while FreeCam flies: vanilla's own values stay
// in place when the module is off or the camera is attached.
fn freecam_pose(partial: f32, position: &mut [f64; 3], yaw: &mut f32, pitch: &mut f32) {
    crate::game::redline::freecam_pose(partial, position, yaw, pitch);
}
