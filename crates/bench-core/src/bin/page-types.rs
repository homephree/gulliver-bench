//! Writes the page's types: `web/src/answers.ts`, the TypeScript of every struct a command of the
//! bench answers with. `tools/page-types.sh` runs this, then formats the file as the rest of the
//! page's code is formatted.

use bench_core::{
    change, commands, compare, find, guide, library, offers, project, setup, share, thing, variant,
    views,
};
use ts_rs::{Config, ExportError, TS};

/// Where the page's source is, from this crate.
const PAGE_SOURCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../web/src");

fn main() -> Result<(), ExportError> {
    // The bench's one large integer is `stamp`, a count of rebuilds: never too large for a
    // JavaScript number.
    let config = Config::new()
        .with_out_dir(PAGE_SOURCE)
        .with_large_int("number");
    // What each command answers, in the table's order. Each brings the types it is made of, and
    // every one of them names `answers.ts` as its file.
    project::ProjectSummary::export_all(&config)?;
    setup::Survey::export_all(&config)?;
    setup::Made::export_all(&config)?;
    library::Library::export_all(&config)?;
    bench_core::check::Checked::export_all(&config)?;
    bench_core::query::Queried::export_all(&config)?;
    bench_core::digest::Digest::export_all(&config)?;
    bench_core::files::FileRead::export_all(&config)?;
    bench_core::files::Written::export_all(&config)?;
    library::Contents::export_all(&config)?;
    bench_core::views::Selectable::export_all(&config)?;
    bench_core::change::ids::Suggested::export_all(&config)?;
    views::Catalogue::export_all(&config)?;
    views::Shown::export_all(&config)?;
    thing::ThingDetails::export_all(&config)?;
    // A property and a link each carry where they are said as fields of their own, so the type the
    // two share is asked for by name.
    thing::Source::export_all(&config)?;
    find::Found::export_all(&config)?;
    project::Revealed::export_all(&config)?;
    variant::Variants::export_all(&config)?;
    change::Changed::export_all(&config)?;
    change::Changes::export_all(&config)?;
    change::Undone::export_all(&config)?;
    share::Shared::export_all(&config)?;
    compare::Compared::export_all(&config)?;
    offers::Offers::export_all(&config)?;
    commands::Stamp::export_all(&config)?;
    guide::Topics::export_all(&config)?;
    guide::Topic::export_all(&config)?;
    commands::CommandSummary::export_all(&config)?;
    bench_core::compact::Compacted::export_all(&config)?;
    bench_core::adopt::Adopted::export_all(&config)?;
    bench_core::Part::export_all(&config)?;
    bench_core::texts::Texts::export_all(&config)?;
    bench_core::texts::Document::export_all(&config)?;
    bench_core::texts::Begun::export_all(&config)?;
    bench_core::saved::SavedViews::export_all(&config)?;
    bench_core::saved::KeptView::export_all(&config)?;
    bench_core::ask::Asked::export_all(&config)?;
    bench_core::saved::Removed::export_all(&config)?;
    // What a call that is refused sends in place of an answer.
    bench_core::Refused::export_all(&config)?;
    Ok(())
}
