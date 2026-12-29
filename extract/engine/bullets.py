"""Writes how long each resonator's bullets live, for those that deal no damage and stand for a while (a field, a summon, a
sword left on the ground) or fire others after a wait: extract/data/bullets/<resonator id>.json, by the game's row
(docs/extract/actions.md "Bullets").

usage: python -I bullets.py [<slug or id> ...] [--build live|beta|<build>] [--calc <a copy of this repo>] [--to <folder>] [--show]   (from extract/engine/)
  no name: every resonator; --to: in place of extract/data/bullets; --show: each row with the game's name for it, in place of writing
  first: frames.exe <build> all, kitbuild <build> all"""
import argparse
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.dirname(HERE)]
from look import game, rows  # noqa: E402
from wuwa_extract import ROOT  # noqa: E402
from buffs import MODES  # noqa: E402
from rows import number  # noqa: E402
