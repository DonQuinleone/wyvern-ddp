pub mod audio;
pub mod backup;
pub mod csv;
mod image;
pub mod pqsheet;
pub mod zip;

use std::path::Path;

use crate::audio::mix::ProjectSource;
use crate::project::Project;
use crate::{Error, Result, ddp};

/// Renders a single CD and writes a DDP 2.00 fileset. For a multi-CD project, write each
/// [`Project::disc_project`] in turn.
pub fn write_ddp(
    project: &Project,
    dir: &Path,
    opts: &ddp::WriteOptions,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<ddp::Written> {
    let n = project.disc_count();
    if n > 1 {
        return Err(Error::Project(format!(
            "the project holds {n} CDs; each is written as its own DDP image"
        )));
    }
    let disc = project.disc();
    let mut source = ProjectSource::new(project)?;
    let mut opts = opts.clone();
    if opts.master_id.is_empty() {
        opts.master_id = project.album.master_id.clone();
    }
    ddp::write(dir, &disc, &mut source, &opts, progress)
}
