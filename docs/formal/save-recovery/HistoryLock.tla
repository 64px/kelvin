------------------------------ MODULE HistoryLock ------------------------------
\* The lock of the local history: crates/engine/src/vcs/local_history.rs HistoryLock (acquire, hold, Drop).
\* Several processes (the app, a second app, a Kelvin command, a sync) run the steps of acquire one by one.
\* Unix: a file `.history/.repo.lock`, made with create_new, broken when its age is over 300 s, removed on Drop.
\* Windows: the same file, but held open with delete-on-close and without FILE_SHARE_DELETE: it cannot be removed
\* while its holder lives, and it vanishes when the holder dies.
EXTENDS Integers, FiniteSets, TLC

CONSTANTS
    Procs,        \* {1, 2, 3}
    Unix,         \* TRUE: macOS or Linux; FALSE: Windows
    Stale,        \* ticks after which the lock file counts as older than 300 s
    MaxTime,      \* bound on time
    Break         \* "none", or the one change of the code that is tried (see Fixed)

VARIABLES file, pc, saw, alive, now

\* file: the lock file; who made it (0 when none); born: the time of its mtime
vars == << file, pc, saw, alive, now >>

Inside == {p \in Procs : pc[p] = "inside" /\ alive[p]}
HolderLives == file.exists /\ file.who \in Inside

\* Break = "ownerdrop": Drop removes the file only if it is its own (a holder that was robbed does not delete a thief's lock)
\* Break = "live": a stale file is broken only when its holder is dead (what flock on the open file gives on Unix)
\* Break = "both": both of the above
OwnDrop == ~Unix \/ Break \in {"ownerdrop", "both"}
LiveBreak == Break \in {"live", "both"}

Init ==
    /\ file = [exists |-> FALSE, who |-> 0, born |-> 0]
    /\ pc = [p \in Procs |-> "idle"]
    /\ saw = [p \in Procs |-> "none"]
    /\ alive = [p \in Procs |-> TRUE]
    /\ now = 0

\* acquire: the age of the file, read from its metadata.
ReadAge(p) ==
    /\ pc[p] = "idle" /\ alive[p]
    /\ saw' = [saw EXCEPT ![p] = IF ~file.exists THEN "none" ELSE IF now - file.born > Stale THEN "stale" ELSE "fresh"]
    /\ pc' = [pc EXCEPT ![p] = "aged"]
    /\ UNCHANGED << file, alive, now >>

\* `let _ = remove_file(&path)`: removes the file that is there now, whoever made it.
Remove(p) ==
    /\ pc[p] = "aged" /\ alive[p]
    /\ pc' = [pc EXCEPT ![p] = "hold"]
    /\ IF saw[p] = "stale" /\ file.exists /\ ~(~Unix /\ Break # "winshare" /\ HolderLives) /\ ~(LiveBreak /\ HolderLives)
         THEN file' = [file EXCEPT !.exists = FALSE, !.who = 0]
         ELSE file' = file
    /\ UNCHANGED << saw, alive, now >>

\* hold: OpenOptions::create_new. It fails when the file exists.
Create(p) ==
    /\ pc[p] = "hold" /\ alive[p]
    /\ IF ~file.exists
         THEN /\ file' = [exists |-> TRUE, who |-> p, born |-> now]
              /\ pc' = [pc EXCEPT ![p] = "inside"]
         ELSE /\ file' = file
              /\ pc' = [pc EXCEPT ![p] = "idle"]
    /\ UNCHANGED << saw, alive, now >>

\* Drop: remove_file(&self.path), on Unix, whoever the file belongs to now.
Leave(p) ==
    /\ pc[p] = "inside" /\ alive[p]
    /\ pc' = [pc EXCEPT ![p] = "idle"]
    /\ IF file.exists /\ (~OwnDrop \/ file.who = p)
         THEN file' = [file EXCEPT !.exists = FALSE, !.who = 0]
         ELSE file' = file
    /\ UNCHANGED << saw, alive, now >>

\* The process dies. Unix: the file stays. Windows: the handle closes and the file goes.
Crash(p) ==
    /\ alive[p]
    /\ alive' = [alive EXCEPT ![p] = FALSE]
    /\ pc' = [pc EXCEPT ![p] = "dead"]
    /\ IF ~Unix /\ file.exists /\ file.who = p
         THEN file' = [file EXCEPT !.exists = FALSE, !.who = 0]
         ELSE file' = file
    /\ UNCHANGED << saw, now >>

Tick == /\ now < MaxTime /\ now' = now + 1 /\ UNCHANGED << file, pc, saw, alive >>

Next == \/ \E p \in Procs : ReadAge(p) \/ Remove(p) \/ Create(p) \/ Leave(p) \/ Crash(p)
        \/ Tick

Spec == Init /\ [][Next]_vars

\* The lock excludes a second process: two live processes are never both inside.
Exclusion == Cardinality(Inside) <= 1

\* Whoever is inside has the lock file: a holder never works without its lock (its file was not removed by another).
HolderHasFile == \A p \in Inside : file.exists /\ file.who = p
=============================================================================
