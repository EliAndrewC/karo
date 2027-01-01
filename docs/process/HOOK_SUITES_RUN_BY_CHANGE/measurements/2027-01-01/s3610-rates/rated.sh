# Counts the rows of the suite rates that were timed at a 25 W cap (S3610). Run from the tree.
echo "rates timed at 25 W: $(grep -c 'at a 25 W cap' tests/hooks/expected-rates.tsv)"
