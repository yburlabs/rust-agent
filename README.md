# rust-bootstrap

`rust-bootstrap` is the template for Rust app repos. Claude Code creates
each app as its own GitHub repo from this template. The app repo gets the
rules, skills, checks, tool configs and CI of this repo.

## What you need

- A GitHub account with access to the `yburlabs` organization.
- The `gh` command, logged in with `gh auth login`.
- `git` and Claude Code.

## Create an app

1. Open a terminal in the `rust-bootstrap` folder.
2. Run `./bin/mise install`.
3. Start Claude Code with `claude`.
4. Write the request, such as `create a new app order-service`.
5. Answer the question about the repo: private or public.

Claude then does these steps:

1. It copies the template to `../<name>` with Copier.
2. It runs `mise run check` and fixes every failure.
3. It creates the GitHub repo `yburlabs/<name>` and pushes `main`.
4. It sets squash merge and the `harness-approved` label.
5. It protects `main`. After this step, all changes go through pull
   requests.

## Work in an app

1. Open a terminal in the app folder, such as `../order-service`.
2. Start Claude Code with `claude`.
3. Write the task.

Claude makes each change on a branch and opens a pull request. You merge
each pull request. If a pull request changes the harness, add the
`harness-approved` label to approve it.

## Get template changes in an app

The template changes over time. To get the changes in an app, write
`update the harness` to Claude Code in the app folder. Claude also does
this at the start of each task.

Claude runs `mise run harness:update` on a new branch and opens a pull
request named `Update the harness from rust-bootstrap`. The update gets
only the changes that are merged to `main` of `rust-bootstrap`.
