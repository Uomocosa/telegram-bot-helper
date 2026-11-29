#[path = "__fakes__/mod.rs"]
pub mod fakes;
#[path = "__fixtures__/mod.rs"]
pub mod fixtures;
#[path = "__queries__/mod.rs"]
pub mod queries;

pub use fakes::fail_always::FAIL_ALWAYS as fail_always;
pub use fakes::fail_on_single_chunk::FAIL_ON_SINGLE_CHUNK as fail_on_single_chunk;
pub use fakes::file_recording_send::FILE_RECORDING_SEND as file_recording_send;
pub use fakes::no_credentials::NO_CREDENTIALS as no_credentials;
pub use fakes::recording_send::RECORDING_SEND as recording_send;
pub use fixtures::artifact::artifact;
pub use fixtures::canvas::canvas;
pub use fixtures::capture::capture;
pub use fixtures::config_with::config_with;
pub use fixtures::dot::dot;
pub use fixtures::reason_for::reason_for;
pub use fixtures::report::report;
pub use fixtures::solid_png::solid_png;
pub use fixtures::staged_artifact::staged_artifact;
pub use fixtures::staging_capture::staging_capture;
pub use fixtures::with_bordered_square::with_bordered_square;
pub use fixtures::with_horizontal_border::with_horizontal_border;
pub use fixtures::with_square::with_square;
pub use fixtures::with_vertical_border::with_vertical_border;
pub use fixtures::write_delivered::write_delivered;
pub use queries::no_staging_left::NO_STAGING_LEFT as no_staging_left;
