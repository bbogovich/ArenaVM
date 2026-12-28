**Requirement.** A character killed before the script has named their death thread still has it run, once.

**Rationale.** Scripts spawn a character and name the thread a moment later: m6-deck8's waits 0.05 s. A shot that lands
in between kills someone with no thread, and a script that counts deaths then waits for good (issue #38). How the
original game treats this is not known, so the behaviour is assumed. Keeping a new arrival from harm would also close
the gap, but nothing known of the original supports it.

**Verification.** Unit tests kill a character before and after the thread is named, and save and load one still owed a
thread. The test player of the recorded routes holds fire for 0.3 s when somebody appears, so no route reaches the case.
