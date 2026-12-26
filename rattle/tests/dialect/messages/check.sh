#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0
# Modified by the Guizo project: correction logarithm-messages of guizo/registry/corrections.toml.

# Runs each build of the program in each way that it panics.
for program; do
  for way in add borrow divide index key radix range remove sum unwrap within zero base logarithm logarithm_two logarithm_ten; do
    "$program" $way 2>&1 | cat
  done 2> /dev/null | diff "$(dirname "$0")/messages.txt" - || exit
done
