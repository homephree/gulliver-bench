//! What `views` answers: the views there are of one target, each with what a person can set about
//! it. It is [`VIEWS`](super::VIEWS) as the page reads it.

use super::View;
use super::controls::CatalogueControl;
use crate::library::{Kind, Target};
use serde::Serialize;
use ts_rs::TS;

/// What `views` answers: the views there are of one target, each with what a person can set about
/// it. The page draws its selectors from this, and holds no list of its own.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Catalogue {
    /// The target that was asked about.
    pub target: String,
    /// Whether the target is a schema or a model.
    pub kind: Kind,
    /// The views of a target of this kind. The first is the one a target opens in.
    pub views: Vec<CatalogueView>,
}

/// One view a target can be shown in.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct CatalogueView {
    /// What `view` takes as its `view`.
    pub name: &'static str,
    /// What a person reads for it.
    pub title: &'static str,
    /// What the view shows, as a sentence.
    pub about: &'static str,
    /// Whether it starts from one chosen thing, given to `view` as `focus`.
    pub focus: bool,
    /// Whether it is a grid of words, not a picture.
    pub grid: bool,
    /// What a person can set about it.
    pub controls: Vec<CatalogueControl>,
}

/// Lists the views there are of one target: each view with its controls, each control with its
/// choices and where it starts.
pub fn catalogue(target: &Target) -> Catalogue {
    let listed = |view: &View| CatalogueView {
        name: view.name,
        title: view.title,
        about: view.about,
        focus: view.focus,
        grid: matches!(view.show, super::Show::Grid(_)),
        controls: view
            .controls
            .iter()
            .map(|setting| setting.offered(target.kind))
            .collect(),
    };
    Catalogue {
        target: target.to_string(),
        kind: target.kind,
        views: View::of_kind(target.kind).map(listed).collect(),
    }
}
