//! A `define_method` loop over another class's constant, named by its qualified path, unrolls from that body's
//! literal, as a loop over the class's own constant does. Spinel refused it as runtime-defined methods.

use super::qualified_loop_app::{app, LIST, SCRIPT};
use roundhouse::project::BuildTarget;

#[test]
fn a_loop_over_another_class_s_constant_unrolls() {
    let (_emitted, errors) = app(LIST).emit(BuildTarget::Spinel);
    assert!(!errors.iter().any(|e| e.contains("runtime-defined method")), "{errors:#?}");
    app(LIST).run_ruby(SCRIPT).assert_passes();
}

/// A constant changed in place (in its body or by its qualified path elsewhere), assigned twice (a literal or not),
/// or whose path another module also nests, is not read from a literal.
#[test]
fn a_constant_changed_elsewhere_is_not_unrolled() {
    for list in [
        "class StatusList\n  STATUSES = %i[pending]\n  STATUSES << :failed\nend\n",
        "class StatusList\n  STATUSES = %i[pending failed]\nend\n\nclass StatusList\n  STATUSES = %i[pending]\nend\n",
        "class StatusList\n  STATUSES = %i[pending]\nend\n\nclass StatusFiller\n  StatusList::STATUSES << :failed\nend\n",
        "class StatusList\n  STATUSES = %i[pending]\nend\n\nclass StatusList\n  STATUSES = %i[pending failed].dup\nend\n",
        "class StatusList\n  STATUSES = %i[pending failed]\nend\n\nmodule Nested\n  class StatusList\n    STATUSES = %i[pending]\n  end\nend\n",
    ] {
        let (_emitted, errors) = app(list).emit(BuildTarget::Spinel);
        assert!(errors.iter().any(|e| e.contains("runtime-defined method")), "{list}: {errors:#?}");
    }
}
