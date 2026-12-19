# The machine a codespace runs a project on: Ubuntu, the program, and the libraries its window is
# linked to. No window is opened there; the page is served to the person's browser.
#
# Built by .github/workflows/codespace.yml, which puts the program's package beside this file as
# gulliver-bench.deb. The guide's topic "In a codespace" says how a project uses the result.
FROM mcr.microsoft.com/devcontainers/base:ubuntu-22.04

COPY gulliver-bench.deb /tmp/gulliver-bench.deb
RUN apt-get update \
    && apt-get install -y --no-install-recommends /tmp/gulliver-bench.deb \
    && rm -rf /var/lib/apt/lists/* /tmp/gulliver-bench.deb

COPY --chmod=755 start.sh /usr/local/bin/gulliver-bench-in-a-codespace
