"""Single writer, immutable snapshots. The same contract serves code and data."""
from dataclasses import dataclass
from pathlib import Path
from tables import read_tables

PROTOCOL = read_tables(Path(__file__).resolve().parents[2] /
                       "research/storage/storage.ontog")["publication.protocol"]


@dataclass(frozen=True, eq=False)
class Snapshot:
    version: int
    value: object


class Publication:
    def __init__(self, value, version=0):
        self.current = Snapshot(version, value)

    def stage(self, version=None):
        return Candidate(self, self.current.version + 1 if version is None else version)


class Candidate:
    def __init__(self, owner, version):
        self.owner, self.base, self.version = owner, owner.current, version
        self.state, self.pending = "published", None
        self.transition("stage", "read-current", version > self.base.version)

    def transition(self, event, evidence, ok):
        row = PROTOCOL.one(before=self.state, ask=event)
        if row["check"] != evidence or not ok:
            raise ValueError(f"failed {event}: {row['check']}")
        self.state = row["after"]

    def verify(self, value, check):
        self.transition("verify", "exact-update", check(self.base.value, value))
        self.pending = Snapshot(self.version, value)

    def publish(self):
        self.transition("publish", "current-base",
                        self.pending is not None and self.base is self.owner.current)
        self.owner.current = self.pending
        return self.pending

    def discard(self):
        self.transition("discard", "keep-current", True)
        self.pending = None
