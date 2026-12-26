# Contributing to Guizo

Guizo is a young fork of Rattle, and a change from you is welcome, whether you write it by hand or with an AI agent. Most of what is open needs no compiler. Where one is needed, [one command](https://guizo-lang.org/install/) installs it, and `guizo bazel` puts it in a checkout, so nobody has to build it first.

## The shortest way in

If you know Rust, write [an everyday program](guizo/everyday/README.md): 30 to 300 lines of ordinary Rust that do something you like. It takes a browser, and nothing to install: a machine with both compilers [opens there too](guizo/everyday/README.md#add-yours). The checks build it with `rustc` and with Guizo, and it stands on [the page of the programs](https://guizo-lang.org/programs/) with your name. If Guizo refuses it, you found a fault, and that is worth as much.

Never proved anything? Take [an everyday program](https://github.com/cfigueiroa/guizo/labels/everyday%20program).

## Your first pull request

1. **Pick one thing.** A [good first issue](https://github.com/cfigueiroa/guizo/labels/good%20first%20issue) says what happens today, which files to change, and how to see that it is done. Write a comment there, so that nobody does it twice. A mistake that you found yourself is as good.
2. **Get the project.** Fork it on GitHub, which these pages also call the forge, and put your fork's name in the third line. If you have a fork of Rattle already, there is nothing to fork: GitHub keeps one for both, so write `YOUR-NAME/rattle` there. The download is about 160 MB. On Windows, do this inside WSL.

   ```sh
   git clone https://github.com/cfigueiroa/guizo
   cd guizo
   git remote add mine https://github.com/YOUR-NAME/guizo
   git switch -c my-change
   ```

3. **Use the address that the forge gives you.** A commit shows the address of its author for good, so the checks refuse a private one. Yours is on [the page of your e-mails](https://github.com/settings/emails).

   ```sh
   git config user.name "YOUR-NAME"
   git config user.email "NUMBER+YOUR-NAME@users.noreply.github.com"
   ```

4. **Make the change, commit it, and run the checks.** They need git and Python 3.11 or later, not the compiler, and take about a minute on Linux. Each one that fails says what to do.

   ```sh
   git add --all
   git commit -m "Say what changes, in one line"
   python3 guizo/tools/run.py check
   ```

5. **Push it, and open the pull request into `main` of `cfigueiroa/guizo`.** Open it at the address below, with your account, the name of your fork (`guizo` or `rattle`) and your branch in it. If your fork is one of Rattle, the address that `git push` prints leads to Rattle, which takes no contributions.

   `https://github.com/cfigueiroa/guizo/compare/main...YOUR-NAME:FORK:my-change?expand=1`

   Put the last line of the checks in the pull request. A person starts the public checks, which can take some hours, and reads the change. If something has to be different, you are told what and why.

   ```sh
   git push mine my-change
   ```

   The push does not take the password of your account. If it asks for one, sign in first with [`gh auth login`](https://cli.github.com/).

## Good places to help

| You know | What there is to do | Do you need the compiler? |
|---|---|---|
| Python or shell | [The tools](guizo/tools) that check the project, and [the command `guizo`](guizo/toolchain/README.md) | Seldom |
| Writing | [The documents](guizo/docs/STATUS.md): a step that is missing, a word that nobody explained, a claim without a source | Seldom |
| HTML, CSS, JavaScript | [The site](guizo/site/README.md), with a checker of proofs that runs in the browser | No |
| Rust | [The everyday programs](guizo/everyday/README.md): one more, of what you like | No |
| Rust, and you want to prove something | [The programs](guizo/programs/README.md): one more example with a promise and its proof | Yes, the one that installs with one command |
| Proofs | [What is known to be wrong](guizo/docs/KNOWN_LIMITATIONS.md) with the checker, and what other forks did about it | It depends on the fault |
| Any of these | Review a merged change, and open an issue with what you would not have accepted | No |

## Before a larger change

- [Questions that you may have](guizo/docs/QUESTIONS.md) answers doubts about the project, and says how to check its claims yourself.
- [The status](guizo/docs/STATUS.md) says what exists, what was only documented and what nobody has tried.
- [guizo/AGENTS.md](guizo/AGENTS.md) has the rules of the fork. They apply to people and to AI agents alike.
- [The charter](guizo/docs/PROJECT_CHARTER.md) says what the project is for and what it will not claim.
- [The roadmap](guizo/docs/ROADMAP.md) says what is wanted next.

## Where a change goes

| You want to change | Rule |
|---|---|
| The fork's documents, registries, tools or workflows, under `guizo/` and `.github/` | Open a pull request. |
| Anything else, which is upstream's code | It is a divergence. Declare it as [DIVERGENCES.md](guizo/docs/DIVERGENCES.md) says, and record the decision when it touches the language, the compiler, a proof or the trusted base. |
| Something that brings code from another project | Follow the [porting policy](guizo/docs/PORTING_POLICY.md) and the [licence policy](guizo/docs/LICENSE_POLICY.md). |

Upstream accepts no contributions. Do not send it pull requests or issues on behalf of this project.

## What a pull request needs

1. The checks pass: `python3 guizo/tools/run.py check`. It runs all of them, also after one that failed, and names the command that runs that one alone.

   A page that repeats a number, a table or a picture of a registry or a record is written by `python3 guizo/tools/run.py refresh`. Run it after you change one of those, and commit what it wrote: `docs-check` fails when a page is behind.

2. Every fact you add carries a [label](guizo/docs/PROJECT_CHARTER.md#how-facts-are-labelled) and a source. A number without a command and a machine is not a measurement.
3. A fix comes with a test that fails without it.
4. Nothing is weakened to pass: no removed test, no relaxed specification, no new axiom without a decision record.
5. No secrets, no personal data, no paths or names of your own machine. That holds for the commits too: author and committer carry an address of a domain the policy allows, which today means a noreply address of the forge. A pushed address cannot be taken back. The one exception is a commit that its author published on Rattle, or in a fork of it, before we invited them: the policy lists it by its hash, and the invitation says that the address stays visible.

## Licence of contributions

Guizo is under Apache-2.0. As section 5 of the licence says, a contribution you submit is under the same licence unless you state otherwise in writing. Only submit what you have the right to submit, and keep the notices of anything you did not write.

## Conduct

See the [code of conduct](CODE_OF_CONDUCT.md).

## Security

Do not open a public issue for a vulnerability. See [SECURITY.md](SECURITY.md).
