# S3706: rounds of waits the sweep never logged

`python3 untold.py 2026-12-26T00:00:00Z`, run 2027-01-01 before the change landed: commits read 163 (one an hour of `staging`); rounds
on `staging` the sweep never logged 1 (F532.T24, F532.T64); rounds told twice running 0; rounds the sweep logged 0.

It reads `waits-on` alone: a round made by a hold or a stopped builder's report is not in it.
