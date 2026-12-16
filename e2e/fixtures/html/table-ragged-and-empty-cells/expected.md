# Ragged rows and empty cells

This page is a sample for the HTML end-to-end tests of the converter. It checks that a table whose rows have different lengths keeps every cell, that a row which is shorter than the header is padded, and that an empty cell stays empty.

The tables below describe a fictional delivery service. The data is invented for the sample, and no real company is described here.

## Orders of one day

The first table has a header of four columns. Some rows fill all four columns, some stop earlier, and one row has an empty cell in the middle.

| Order | City | Weight | Note |
| - | - | - | - |
| A-101 | Oslo | 2 kg | Leave at the door |
| A-102 | Bergen | 5 kg |   |
| A-103 | Oslo |   | Weight was not measured |
| A-104 | Tromso | 1 kg | Fragile |
| A-105 | Bergen |   |   |
| A-106 |   | 7 kg | City is unknown |
| A-107 |   |   |   |
| A-108 | Oslo | 3 kg |   |

The rows that stop early are not errors. They are what a table looks like when the data was collected by hand and some values are missing, and the converter has to show the missing values as empty cells rather than as text.

## A weekly schedule

The second table is a schedule. The empty cells mean that nothing happens in that slot, and the header has five columns.

| Day | Morning | Afternoon | Evening | Night |
| - | - | - | - | - |
| Monday | Sorting | Delivery |   |   |
| Tuesday | Sorting |   | Delivery |   |
| Wednesday |   | Delivery | Delivery |   |
| Thursday | Sorting | Delivery |   | Storage |
| Friday | Sorting |   |   |   |
| Saturday |   | Delivery |   |   |
| Sunday |   |   |   |   |

The last row of the schedule has no work at all. It is still a row, and the result has to show it with five empty cells instead of dropping it.

## Stock of a small warehouse

The third table has a header of three columns and rows of two kinds: rows that are complete and rows that are missing the last value.

| Item | Shelf | Count |
| - | - | - |
| Boxes | North | 120 |
| Tape | North |   |
| Labels | South | 400 |
| Scales |   | 2 |
| Gloves | South |   |
| Markers | West | 35 |
| Bags |   |   |

A row that ends after the second cell leaves the third cell empty. The converter pads such a row, so the result has the same number of columns in every row.

## What the result has to keep

Every table on this page has to arrive in the result with the same number of columns in every row. A short row is padded with empty cells, and an empty cell stays empty.

The padding is a detail of the implementation, not a promise of the guide. What the guide promises is that the table is compact, and that is what the result shows.

The order of the rows is the order of the source page. A row that looks empty is still a row, and it keeps its place between its neighbours.

## Deliveries of one week

The fourth table has a header of five columns. The rows are short in different places, so the result has to pad them in different columns.

| Day | Route | Driver | Vehicle | Comment |
| - | - | - | - | - |
| Monday | North | Anna | Van | On time |
| Monday | South | Boris | Car |   |
| Tuesday | North | Anna |   | Vehicle was in service |
| Tuesday | East |   | Van | Driver was replaced |
| Wednesday | South | Boris | Car | Late by one hour |
| Wednesday |   | Vera | Van |   |
| Thursday | North | Anna | Van |   |
| Thursday | East | Vera |   |   |
| Friday | South | Boris | Car | Two extra stops |
| Friday | North |   |   | Route was cancelled |
| Saturday | East | Vera | Van | Short shift |
| Saturday |   |   |   | No delivery |
| Sunday | North |   |   |   |

The fifth table has a header of three columns and rows that are complete, short or empty in the middle.

| Item | Shelf | Count |
| - | - | - |
| Envelopes | North | 300 |
| Envelopes | South |   |
| Boxes |   | 120 |
| Boxes | West |   |
| Tape | North | 40 |
| Tape |   |   |
| Labels | South | 400 |
| Labels | West | 150 |
| Gloves |   | 20 |
| Gloves | South |   |
| Markers | West | 35 |
| Bags | North | 80 |
| Bags |   |   |
| Scales | West | 2 |

The last table shows the three shapes a row can have: complete, short and empty in the middle. All three shapes appear in one table, so the result can be checked row by row.

## Returns of one day

The sixth table is a list of returns. A return is a parcel that came back, and most rows are missing at least one value.

| Parcel | Reason | Weight | Comment |
| - | - | - | - |
| R-01 | Wrong address | 1 kg | Address was incomplete |
| R-02 | Nobody at home |   | Second attempt failed |
| R-03 |   | 3 kg | Reason was not recorded |
| R-04 | Damaged | 2 kg |   |
| R-05 | Wrong address |   |   |
| R-06 |   |   | Everything is missing |
| R-07 | Refused | 5 kg | Refused at the door |
| R-08 | Nobody at home | 1 kg |   |

The table closes the page. Every shape of row appears in it at least once, so the whole page can be checked with one pass over the result.
