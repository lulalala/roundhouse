//! CarrierWave's `mount_uploader :image, ImageUploader` in a model body.
//!
//! The column holds the stored filename, but the attribute reads back as the
//! uploader (`image.versions`, `image.url`). The call is the gem's own class
//! method, so the Ruby family replays it and the strict targets refuse it by
//! name, where it used to be an unmodeled DSL call that left `image` typed as
//! the column's `String?`.
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use roundhouse::analyze::{diagnose, Analyzer};
use roundhouse::ingest::ingest_app_from_tree;
use roundhouse::project::{self, BuildTarget};
use roundhouse::App;

const LOCK: &str = "GEM\n  remote: https://rubygems.org/\n  specs:\n    carrierwave (3.1.4)\n    rails (8.0.0)\n\nPLATFORMS\n  ruby\n\nDEPENDENCIES\n  carrierwave\n  rails (~> 8.0)\n\nBUNDLED WITH\n   2.5.0\n";
const SCHEMA: &str = "ActiveRecord::Schema.define do\n  create_table \"images\", force: :cascade do |t|\n    t.string \"image\"\n  end\nend\n";
const APPLICATION_RECORD: &str = "class ApplicationRecord < ActiveRecord::Base\n  self.abstract_class = true\nend\n";
const UPLOADER: &str = "class ImageUploader < CarrierWave::Uploader::Base\nend\n";
const IMAGE: &str = "class Image < ApplicationRecord\n  mount_uploader :image, ImageUploader\n\n  def versions_size\n    image.versions.size\n  end\n\n  def thumb\n    image_url\n  end\nend\n";

fn app(lock: Option<&str>) -> App {
    let mut files = vec![
        ("db/schema.rb", SCHEMA),
        ("app/models/application_record.rb", APPLICATION_RECORD),
        ("app/uploaders/image_uploader.rb", UPLOADER),
        ("app/models/image.rb", IMAGE),
    ];
    if let Some(lock) = lock {
        files.push(("Gemfile.lock", lock));
    }
    let tree: HashMap<PathBuf, Vec<u8>> = files.iter().map(|(p, t)| (PathBuf::from(p), t.as_bytes().to_vec())).collect();
    let mut app = ingest_app_from_tree(tree).expect("ingest");
    Analyzer::new(&app).analyze(&mut app);
    app
}

#[test]
fn the_mounted_attribute_reads_as_the_uploader_not_the_column() {
    let app = app(Some(LOCK));
    let failures: Vec<String> =
        diagnose(&app).into_iter().filter(|d| d.code() == "send_dispatch_failed").map(|d| d.message).collect();
    assert!(failures.is_empty(), "image is typed as its uploader: {failures:?}");
}

#[test]
fn the_ruby_family_replays_the_gem_call() {
    let files = project::target_files(&app(Some(LOCK)), Path::new("."), BuildTarget::Ruby).expect("emit");
    let model = &files.iter().find(|(p, _)| p == "app/models/image.rb").expect("model emitted").1;
    assert!(model.contains("mount_uploader :image, ImageUploader"), "{model}");
}

#[test]
fn without_carrierwave_in_the_lockfile_the_call_is_not_claimed() {
    let app = app(None);
    let refused = diagnose(&app).into_iter().filter(|d| d.code() == "unsupported").collect::<Vec<_>>();
    assert!(refused.iter().any(|d| d.message.contains("mount_uploader")), "{refused:?}");
}

fn mount_refusals(target: BuildTarget) -> Vec<String> {
    let app = app(Some(LOCK));
    let (_, diagnostics) = roundhouse::emit::diagnostics::scope(|| project::target_files(&app, Path::new("."), target));
    diagnostics.into_iter().map(|d| d.message).filter(|m| m.contains("mount_uploader")).collect()
}

#[test]
fn spinel_refuses_the_call_by_name_until_it_carries_the_gem() {
    let refused = mount_refusals(BuildTarget::Spinel);
    assert!(refused.iter().any(|m| m.contains("does not carry")), "{refused:?}");
    assert!(mount_refusals(BuildTarget::Ruby).is_empty());
    assert!(mount_refusals(BuildTarget::Jruby).is_empty());
}
