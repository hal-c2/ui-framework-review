//! Small read-only list models the panes show: the open message's
//! attachments and its earlier messages (`Records`, made by the store) and
//! a text's paragraphs (`Paragraphs`, made by a view). A delegate reads a
//! row through typed `required property` roles, so the view never reads a
//! member of an untyped value.

use std::cell::RefCell;
use std::rc::Rc;

use ljos::prelude::*;

use crate::format;

#[derive(Default)]
struct TableState {
    roles: &'static [&'static str],
    rows: Vec<Vec<Value>>,
    signals: Option<ModelSignals>,
}

/// Rows of values under fixed roles, shared by the model the engine reads
/// and the object that changes them.
#[derive(Clone, Default)]
pub struct Table(Rc<RefCell<TableState>>);

impl std::fmt::Debug for Table {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Table")
    }
}

impl Table {
    pub fn new(roles: &'static [&'static str]) -> Table {
        Table(Rc::new(RefCell::new(TableState { roles, ..TableState::default() })))
    }

    /// Makes this table `obj`'s list model.
    fn attach(&self, engine: &Engine, obj: ObjectId) -> Result<(), EngineError> {
        let signals = engine.set_list_model(obj, Rc::new(self.clone()))?;
        self.0.borrow_mut().signals = Some(signals);
        Ok(())
    }

    /// Every row anew; the view builds its delegates again.
    fn reset(&self, engine: &Engine, rows: Vec<Vec<Value>>) {
        self.0.borrow_mut().rows = rows;
        let signals = self.0.borrow().signals.clone();
        if let Some(s) = signals {
            s.model_reset(engine);
        }
    }

    pub fn len(&self) -> usize {
        self.0.borrow().rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, row: usize, role: &str) -> Value {
        self.data(row, role)
    }

    /// One value changed in place.
    fn set(&self, engine: &Engine, row: usize, role: &str, value: Value) {
        {
            let mut st = self.0.borrow_mut();
            let Some(k) = st.roles.iter().position(|r| *r == role) else { return };
            let Some(cells) = st.rows.get_mut(row) else { return };
            cells[k] = value;
        }
        let signals = self.0.borrow().signals.clone();
        if let Some(s) = signals {
            s.data_changed(engine, row, 1, &[role]);
        }
    }
}

impl LjosListModel for Table {
    fn row_count(&self) -> usize {
        self.0.borrow().rows.len()
    }

    fn role_names(&self) -> Vec<Atom> {
        self.0.borrow().roles.iter().map(|r| Atom::from(*r)).collect()
    }

    fn data(&self, row: usize, role: &str) -> Value {
        let st = self.0.borrow();
        let Some(k) = st.roles.iter().position(|r| *r == role) else { return Value::Undefined };
        st.rows.get(row).map_or(Value::Undefined, |cells| cells[k].clone())
    }
}

/// A list the store fills: rows under fixed roles, and how many there are.
#[derive(Debug, Default, LjosObject)]
#[ljos(module = "Inbox", name = "Records", uncreatable)]
pub struct Records {
    #[ljos(notify, readonly)]
    pub count: i32,
    #[ljos(skip)]
    pub table: Table,
}

/// A `Records` object made by Rust, and its table.
#[derive(Clone, Debug)]
pub struct RecordsRef {
    pub obj: ObjectId,
    pub table: Table,
}

impl RecordsRef {
    /// A new list with `roles`, owned by `owner`.
    pub fn create(engine: &Engine, owner: ObjectId, roles: &'static [&'static str]) -> Result<Self, EngineError> {
        let table = Table::new(roles);
        let obj = engine.create_native(Records { count: 0, table: table.clone() }, Some(owner))?;
        table.attach(engine, obj)?;
        Ok(RecordsRef { obj, table })
    }

    pub fn reset(&self, engine: &Engine, rows: Vec<Vec<Value>>) -> Result<(), EngineError> {
        let n = rows.len() as i32;
        self.table.reset(engine, rows);
        Cx::new(engine, self.obj).set(Records::COUNT, n)
    }

    pub fn set(&self, engine: &Engine, row: usize, role: &str, value: Value) {
        self.table.set(engine, row, role, value);
    }
}

pub const PARA_ROLES: &[&str] = &["level", "text"];

/// A plain text as paragraphs (`format::paragraphs`): a list model with the
/// roles `level` (how deep it is quoted) and `text` (styled text, links
/// made clickable), made again whenever `text` changes.
#[derive(Debug, LjosObject)]
#[ljos(module = "Inbox", name = "Paragraphs")]
pub struct Paragraphs {
    #[ljos(notify)]
    pub text: String,
    #[ljos(notify, readonly)]
    pub count: i32,
    #[ljos(skip)]
    pub table: Table,
}

impl Default for Paragraphs {
    fn default() -> Self {
        Paragraphs { text: String::new(), count: 0, table: Table::new(PARA_ROLES) }
    }
}

fn fill(cx: &Cx) -> Result<(), EngineError> {
    let (table, text) = cx.with::<Paragraphs, _>(|p| (p.table.clone(), p.text.clone()))?;
    let rows: Vec<Vec<Value>> = format::paragraphs(&text)
        .into_iter()
        .map(|p| vec![Value::from(p.level as i32), Value::from(p.text.as_str())])
        .collect();
    let n = rows.len() as i32;
    table.reset(cx.engine, rows);
    cx.set(Paragraphs::COUNT, n)
}

#[ljos_impl]
impl Paragraphs {
    #[ljos(on_complete)]
    fn completed(cx: &Cx) -> Result<(), EngineError> {
        let table = cx.with::<Paragraphs, _>(|p| p.table.clone())?;
        table.attach(cx.engine, cx.this)?;
        let this = cx.this;
        cx.engine.connect_by_name(this, "textChanged", move |engine, _| {
            if let Err(e) = fill(&Cx::new(engine, this)) {
                engine.warn(format!("Paragraphs: {e}"));
            }
        })?;
        fill(cx)
    }
}
