---
type: Attested Computation
runtime: sql
parameters:
  - name: month
    type: date
    required: true
---
# Computation

```sql
SELECT sum(amount) FROM orders WHERE month = :month
```
