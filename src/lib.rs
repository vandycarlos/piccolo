#![allow(
    clippy::blocks_in_conditions,
    clippy::clone_on_copy,
    clippy::collapsible_if,
    clippy::derivable_impls,
    clippy::get_first,
    clippy::implicit_saturating_sub,
    clippy::len_zero,
    clippy::len_without_is_empty,
    clippy::let_and_return,
    clippy::legacy_numeric_constants,
    clippy::manual_map,
    clippy::manual_range_contains,
    clippy::match_like_matches_macro,
    clippy::module_inception,
    clippy::needless_arbitrary_self_type,
    clippy::never_loop,
    clippy::needless_bool,
    clippy::needless_borrow,
    clippy::needless_late_init,
    clippy::needless_lifetimes,
    clippy::needless_range_loop,
    clippy::neg_cmp_op_on_partial_ord,
    clippy::ptr_offset_with_cast,
    clippy::redundant_closure,
    clippy::type_complexity,
    clippy::unnecessary_lazy_evaluations,
    clippy::useless_conversion,
    clippy::useless_format,
    clippy::while_let_loop,
    clippy::while_let_on_iterator,
    deprecated
)]

pub mod any;
pub mod async_callback;
pub mod callback;
pub mod closure;
pub mod compiler;
pub mod constant;
pub mod conversion;
pub mod error;
pub mod finalizers;
pub mod fuel;
pub mod function;
pub mod io;
pub mod lua;
pub mod meta_ops;
pub mod opcode;
pub mod registry;
pub mod stack;
pub mod stash;
pub mod stdlib;
pub mod string;
pub mod table;
pub mod thread;
pub mod types;
pub mod userdata;
pub mod value;

pub use self::{
    async_callback::{SequenceReturn, async_sequence},
    callback::{BoxSequence, Callback, CallbackFn, CallbackReturn, Sequence, SequencePoll},
    closure::{Closure, CompilerError, FunctionPrototype},
    constant::Constant,
    conversion::{FromMultiValue, FromValue, IntoMultiValue, IntoValue, Variadic},
    error::{Error, ExternError, RuntimeError, TypeError},
    fuel::Fuel,
    function::Function,
    lua::{Context, Lua},
    meta_ops::MetaMethod,
    registry::{Registry, Singleton},
    stack::Stack,
    stash::{
        StashedCallback, StashedClosure, StashedError, StashedExecutor, StashedFunction,
        StashedString, StashedTable, StashedThread, StashedUserData, StashedValue,
    },
    string::String,
    table::Table,
    thread::{Execution, Executor, ExecutorMode, Thread, ThreadMode},
    userdata::UserData,
    value::Value,
};
