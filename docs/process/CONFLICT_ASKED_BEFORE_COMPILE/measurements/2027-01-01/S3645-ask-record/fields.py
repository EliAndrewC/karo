# says how many bytes each field of a review record holds: fields.py <the record>
import json, sys

for field, held in json.load(open(sys.argv[1])).items():
    print(field, len(json.dumps(held)))
