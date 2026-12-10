/* The bindgen input for `opendiads-rte-sys`.
 *
 * One file, two headers: bindgen's CLI takes a single header argument, so the two the crate
 * needs are combined here. build.rs calls `.header()` twice instead, which bindgen's API
 * allows; this wrapper is the equivalent for the standalone idempotence check.
 *
 * Keeping it beside the crate (not in the subrepo) is deliberate: it is a property of THIS
 * binding, not of the runtime core.
 */
#include "opendiads_bc.h"
#include "opendiads_ring.h"
