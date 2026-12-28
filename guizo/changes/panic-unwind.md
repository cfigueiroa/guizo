### Added

- A program that is built without a proof can take `--panic unwind`. A panic then runs the destructors, and `catch_unwind` gives an `Err`. A panic that would leave a thread or a destructor still ends the process, and a build with a proof refuses the option. By noler-projects, of Open Rattle.
