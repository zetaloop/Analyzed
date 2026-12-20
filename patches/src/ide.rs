use r#override::{PackageDir, Source, item, root};

use std::error::Error;

pub(super) fn patch(sources: &mut PackageDir) -> Result<(), Box<dyn Error>> {
    sources.edit("src/lib.rs", patch_ide_source)?;
    sources.edit("src/status.rs", |source| {
        source
            .select(item("status").pattern("BuiltCrateData"))?
            .add_rest()
    })?;
    sources.edit(
        "src/syntax_highlighting/tests.rs",
        patch_syntax_highlighting_benches,
    )?;
    Ok(())
}

fn patch_ide_source(source: &mut Source) -> Result<(), Box<dyn Error>> {
    source
        .select(root())?
        .mount_module("mod visibility", "visibility.rs")?;
    source
        .select(item("Analysis"))?
        .add_field("guard: crate::visibility::AnalysisGuard")?;
    for constructor in [
        "AnalysisHost::analysis",
        "Analysis::from_ra_fixture_with_on_cursor",
    ] {
        source
            .select(item(constructor).record("Analysis"))?
            .add_field("guard: Default::default()")?;
    }
    source
        .select(item("AnalysisHost::trigger_garbage_collection").call("hir::collect_ty_garbage"))?
        .set_value("self.db.request_garbage_collection()")?;
    source
        .select(item("Analysis::source_root_id").call("source_root_id"))?
        .wrap("{ let root = _; db.source_root(root).source_root(db).base.unwrap_or(root) }")?;
    source
        .select(item("Analysis::with_db").call("Cancelled::catch"))?
        .wrap("_.inspect_err(|_| self.mark_cancelled())")?;

    Ok(())
}

// These benchmarks load bench_data from the upstream repository.
fn patch_syntax_highlighting_benches(source: &mut Source) -> Result<(), Box<dyn Error>> {
    for benchmark in [
        "benchmark_syntax_highlighting_long_struct",
        "syntax_highlighting_not_quadratic",
        "benchmark_syntax_highlighting_parser",
    ] {
        source
            .select(item(benchmark))?
            .add_attribute("#[ignore = \"bench_data not available in registry packages\"]")?;
    }
    Ok(())
}
