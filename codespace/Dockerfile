# The machine a codespace runs a project on: Ubuntu, the program, the libraries its window is linked
# to, and Gulliver's own program, which fetches the repositories a project's library names. No window is opened there; the page is served to the person's browser.
#
# Built by .github/workflows/codespace.yml, which puts the program's package beside this file as
# gulliver-bench.deb and Gulliver's program as gulliver. The guide's topic "In a codespace" says how a project uses the result.
FROM mcr.microsoft.com/devcontainers/base:ubuntu-22.04

COPY gulliver-bench.deb /tmp/gulliver-bench.deb
RUN apt-get update \
    && apt-get install -y --no-install-recommends /tmp/gulliver-bench.deb \
    && rm -rf /var/lib/apt/lists/* /tmp/gulliver-bench.deb

COPY --chmod=755 gulliver /usr/local/bin/gulliver
COPY --chmod=755 start.sh /usr/local/bin/gulliver-bench-in-a-codespace
