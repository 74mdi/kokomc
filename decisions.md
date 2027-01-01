# Decisions

Why a number or a shape is what it is, so the next person does not have to guess whether it was
reasoned about or inherited. One entry per decision, newest last.

## The disk guard checks the phase it precedes, not the whole gate (2027-01-01)

Two numbers had grown into the release loop's disk checks and neither was measured together with
the other: `KOKOMC_DISK_NEED_MB=3072` and a 4096 MB "want", plus a hardcoded 2048 MB before the
test link, plus the release wrapper's own margins of 2048 MB cold and 1024 MB warm. On 2027-01-01
the gate refused to start with 5103 MB free because the wrapper wanted 5120, 17 MB more, and a
later run built happily from 5651 MB. That is a threshold refusing for a reason that is not the
build's.

The peaks were then measured, sampling free space every 2 s on the shared host:

- a cold `cargo build -p kokomc`: 2968 MB
- `cargo clippy --workspace --all-targets` on the warm target: 344 MB
- `cargo test --workspace`: 564 MB
- so a whole cold gate peaks at about 3918 MB, not 5.1 GB

The defect was placement, not size. The script's 3072 MB hard stop ran *after* the wrapper had
already built the binary, so a cold gate effectively needed 3072 MB free on top of the 2968 MB the
build had just spent - about 6 GB - while the whole gate uses 3918. A stop applied after a build
cannot protect that build; it can only refuse the work that comes next.

The shape now: `KOKOMC_DISK_NEED_MB` stays 3072 as the before-the-build requirement, and the guard
asks for the phase it actually precedes - 3072 MB when the binary is still to be built, 1024 MB
(`KOKOMC_DISK_CHECKS_MB`) when it is already there, and 1024 MB (`KOKOMC_DISK_TEST_MB`) before the
test link against the 564 MB measured. The wrapper's cold start is 4608 MB (3072 plus a 1536 MB
margin, against the 3918 MB peak) and its warm start 3584 MB. Every refusal names the phase and the
number it wanted, so the next person knows what to free rather than that something is short.
