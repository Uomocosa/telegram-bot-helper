pub struct GpuiState {
    pub label: String,
    pub apply: fn(&mut gpui::Window, &mut gpui::App),
}

pub struct GpuiTimeline {
    pub label: String,
    pub frames: u32,
    pub fps: u32,
    pub apply: fn(&mut gpui::Window, &mut gpui::App),
}
