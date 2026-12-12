//! What `views` answers: the views there are of one target, each with what a person can set about
//! it. It is [`VIEWS`](super::VIEWS) as the page reads it.

use super::budget::{BUDGET, Budget};
use super::controls::CatalogueControl;
use super::{Show, View};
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
    /// How much a picture may hold. One with more is drawn folded, every container shut, or is
    /// listed as tables where that is not enough; its answer says so, as `over`.
    pub budget: Budget,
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
    /// Whether it lists what a query answers, and so is there only while `select` is a query.
    pub of_a_query: bool,
    /// The form its answer takes, which is the `kind` of what `view` answers.
    pub form: Form,
    /// What a person can set about it.
    pub controls: Vec<CatalogueControl>,
}

/// The form a view's answer takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts", rename_all = "lowercase")]
pub enum Form {
    /// Drawn: SVG, laid out.
    Picture,
    /// Rows and columns of words, which link to which.
    Grid,
    /// Words, thing by thing.
    Words,
    /// Tables of things.
    Tables,
}

/// Lists the views there are of one target: each view with its controls, each control with its
/// choices and where it starts.
pub fn catalogue(target: &Target) -> Catalogue {
    let listed = |view: &View| CatalogueView {
        name: view.name,
        title: view.title,
        about: view.about,
        focus: view.focus,
        of_a_query: matches!(view.show, Show::Rows),
        form: view.show.form(),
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
        budget: BUDGET,
    }
}
