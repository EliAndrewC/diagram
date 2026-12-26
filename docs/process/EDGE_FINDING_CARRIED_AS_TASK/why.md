Each fix-up holds a whole batch while it is built and checked. For a rare case in work that otherwise stands, every change in the
batch waits on something none of them needs.

- **`edge_carried`: such a finding says that the work is right and one corner of it is not.** Nothing built on it changes, by the
  class's own definition, so it is as easy to mend a day later. The task names the commit, so what was found is not traced again.
  - The class is the reviewer's word, and no one checks it. An edge case that is really a redo would be let through.
  - It covers a batch's own review. A review of a fix-up has its own way to let a finding pass.
- **`closed_to_standalone`: `make task-add` refuses a filing into such a feature**, and a carry has no one to read the refusal, so the
  finding would hold its batch for want of a place. The standalone tasks are never closed or full.
- **`others_in_place`: these change what others build on**, or show that the task did something else than was asked. Later work would
  stand on the fault.
- **`prose_held_back`: a carried finding is one more task open**, and the trial may not trade slow landings for a growing pile. The bar of
  0.7 is the GM's; the ratio was past it before the trial began, so only the class with the most to gain was let through.
- **`refused_filing_red`: a finding neither fixed nor filed would be lost**, so the batch waits.
