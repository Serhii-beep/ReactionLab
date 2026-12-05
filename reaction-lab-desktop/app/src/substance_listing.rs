use crate::answer_failure::AnswerFailure;
use crate::answer_topic::AnswerTopic;
use crate::catalog::Catalog;
use crate::cursor_page::CursorPage;
use crate::form_encoding::FormEncoding;
use crate::listing_kind::ListingKind;
use crate::substance_summary::SubstanceSummary;

pub(crate) struct SubstanceListing {
    kind: ListingKind,
    term: String,
    element: Option<String>,
    scope: Option<String>,
    cursor: Option<String>,
    loaded: Vec<SubstanceSummary>,
    page: CursorPage<SubstanceSummary>,
    shown: Vec<SubstanceSummary>,
    loading: bool,
    unavailable: bool,
    generation: u64,
}

impl SubstanceListing {
    pub(crate) fn new(kind: ListingKind) -> Self {
        Self {
            kind,
            term: String::new(),
            element: None,
            scope: None,
            cursor: None,
            loaded: Vec::new(),
            page: CursorPage::default(),
            shown: Vec::new(),
            loading: false,
            unavailable: false,
            generation: 0,
        }
    }

    pub(crate) fn items(&self) -> &[SubstanceSummary] {
        &self.shown
    }

    pub(crate) fn is_loading(&self) -> bool {
        self.loading
    }

    pub(crate) fn has_more(&self) -> bool {
        !self.loading && self.page.has_more
    }

    pub(crate) fn unavailable(&self) -> bool {
        self.unavailable
    }

    pub(crate) fn show(&mut self, catalog: &mut Catalog, term: String, element: Option<String>) {
        let scope =
            format!("{}|{}|{}", catalog.release().unwrap_or_default(), term, element.as_deref().unwrap_or_default());

        if self.scope.as_deref() == Some(scope.as_str()) {
            return;
        }

        self.term = term;
        self.element = element;
        self.scope = Some(scope);
        self.cursor = None;
        self.loaded.clear();
        self.fetch(catalog);
    }

    pub(crate) fn restart(&mut self, catalog: &mut Catalog) {
        if self.scope.is_some() {
            self.scope = None;
            self.show(catalog, self.term.clone(), self.element.clone());
        }
    }

    pub(crate) fn more(&mut self, catalog: &mut Catalog) {
        let Some(next) = self.page.next_cursor.clone() else {
            return;
        };

        self.loaded.append(&mut self.page.items);
        self.cursor = Some(next);
        self.fetch(catalog);
    }

    pub(crate) fn receive(&mut self, generation: u64, answer: Result<CursorPage<SubstanceSummary>, AnswerFailure>) {
        if generation != self.generation {
            return;
        }

        self.loading = false;
        self.unavailable = matches!(answer, Err(AnswerFailure::Unavailable));
        self.page = answer.unwrap_or_default();
        self.shown = self.loaded.iter().chain(&self.page.items).cloned().collect();
    }

    fn fetch(&mut self, catalog: &mut Catalog) {
        let mut pairs: Vec<(&str, &str)> = Vec::new();

        if !self.term.is_empty() {
            pairs.push(("q", &self.term));
        } else if let Some(element) = &self.element {
            pairs.push(("element", element));
        }

        if let Some(cursor) = &self.cursor {
            pairs.push(("cursor", cursor));
        }

        let path = format!("substances{}", FormEncoding::query(&pairs));

        self.generation += 1;
        self.loading = true;
        catalog.ask(AnswerTopic::Substances { listing: self.kind, generation: self.generation }, path);
    }
}
