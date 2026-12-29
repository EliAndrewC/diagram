# The map project's operations. Its own targets stand in the files that scripts/make/project.mk names; every other is the factory's, taken from
# the running build of its tools (`make running-build`), which this file starts by its fixed place.
TOOLS_AT := $(HOME)/.cache/l7r-tools/running
export KARO_PROJECT_TREE := $(CURDIR)
include $(TOOLS_AT)/Makefile
