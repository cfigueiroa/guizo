# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""The programs that the tests run, for 64-bit ARM Linux.

    bazel build --aspects //tests/arm64:defs.bzl%for_arm64 --output_groups for_arm64 TEST...

Each TEST that runs a program gets a folder TEST.for_arm64 beside its program. The folder has that program for
ARM, what it reads and prints, and a script `run.sh` that checks it as the test does. With EMULATOR, the script
runs the program under that.
"""

load("//bazel:rules.bzl", "CrateInfo")

_SCRIPT = """#!/bin/sh
cd "$(dirname "$0")" || exit
TEST_TMPDIR=$(mktemp -d) || exit
export TEST_TMPDIR
{limits}{variables}$EMULATOR ./program {arguments} < {input} > "$TEST_TMPDIR/output"{signal}
status=$?
echo "exited with $status"
[ $status = {status} ] && cmp {output} "$TEST_TMPDIR/output"
"""

_SIGNAL = """ &
while [ ! -s "$TEST_TMPDIR/output" ] && kill -0 $!; do sleep 0.01; done
kill -{} $!
wait $!"""

def _for_arm64_impl(target, ctx):
    test = ctx.rule.attr
    if ctx.rule.kind != "_run_test" or not CrateInfo in test.program:
        return []
    program = test.program

    # The baseline and O3 twins have the same MIR.
    if "." in program.label.name:
        return []

    folder = target.label.name + ".for_arm64/"
    bodies = program[CrateInfo].bodies
    image = ctx.actions.declare_file(folder + "program")
    arguments = ctx.actions.args()
    arguments.add("--unproved")
    arguments.add("--crate-name", program.label.name)
    arguments.add("--output", image)
    arguments.add_all(bodies)
    ctx.actions.run(
        executable = ctx.executable._rattle_arm64,
        arguments = [arguments],
        inputs = bodies,
        outputs = [image],
        mnemonic = "RattleArm64",
        progress_message = "Compiling %{label} for ARM",
    )

    files = [image]
    names = {}
    for name in ["input", "output"]:
        source = getattr(ctx.rule.file, name)
        names[name] = "/dev/null"
        if source:
            copy = ctx.actions.declare_file(folder + name)
            ctx.actions.symlink(output = copy, target_file = source)
            files.append(copy)
            names[name] = name

    script = ctx.actions.declare_file(folder + "run.sh")
    ctx.actions.write(script, _SCRIPT.format(
        limits = "".join(["ulimit %s || exit\n" % limit for limit in test.ulimits]),
        variables = "".join(["%s='%s' " % it for it in test.variables.items()]),
        arguments = " ".join(["'%s'" % word for word in test.arguments]) or "\"$TEST_TMPDIR\"",
        input = names["input"],
        output = names["output"],
        signal = _SIGNAL.format(test.signal) if test.signal else "",
        status = test.status,
    ), is_executable = True)
    return [OutputGroupInfo(for_arm64 = depset(files + [script]))]

for_arm64 = aspect(
    implementation = _for_arm64_impl,
    attrs = {
        "_rattle_arm64": attr.label(default = "//compiler/cli/arm64:rattle_arm64", executable = True, cfg = "target"),
    },
)
