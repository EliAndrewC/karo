# S3767: the switch categories and the pool's log (2027-01-01)

Method: `holds.py` reads the coordinator's `.settings/switches.toml` and the pool's log. Neither switch stood as the task was built, so both
figures read 0 before the change (`out.txt`): the fault was seen in the code (`pool_hold/category.rs` `standing`), in no look.
