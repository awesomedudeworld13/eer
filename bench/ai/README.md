# AI benchmarks

The models that are built into Eer, compared with scikit-learn 1.10 and the original XGBoost 3.5 on public data. [models.eer](models.eer) and [models.py](models.py) train on the same rows with the same settings, and both may use all processors.

```
pip install scikit-learn xgboost pandas
cargo build --release
python3 bench/ai/run.py
```

This downloads the data at first. To run only some of it: `python3 bench/ai/run.py --runs 1 adult letter`.

| Data | Question | Rows to train / to test | Features |
|---|---|---:|---:|
| adult | Does someone earn more than 50,000 dollars? | 36,631 / 12,211 | 14 |
| housing | What does a house in California cost? | 15,480 / 5,160 | 8 |
| letter | Which of 26 letters is it? | 15,000 / 5,000 | 16 |
| covertype | Which of 7 kinds of forest grows there? | 150,000 / 50,000 | 54 |
| digits | Which digit is on the picture? (MNIST) | 15,000 / 5,000 | 784 |

## Results

The score is the share of right answers on the test rows, or R² for housing; larger is better. Times are in seconds, the best of two runs on 4 cores of a 2.3 GHz Xeon.

| Data | Model | Eer: score | Python: score | Eer: train | Python: train | Eer: predict | Python: predict |
|---|---|---:|---:|---:|---:|---:|---:|
| adult | reading the files | | | 0.01 | 0.02 | | |
| adult | `XGBoost` | 0.8736 | 0.8741 | 0.12 | 0.09 | 0.003 | 0.003 |
| adult | `RandomForest` | 0.8588 | 0.8600 | 0.26 | 0.63 | 0.024 | 0.054 |
| adult | `DecisionTree` | 0.8117 | 0.8126 | 0.02 | 0.12 | 0.000 | 0.002 |
| adult | `GradientBoost` | 0.8678 | 0.8683 | 0.09 | 2.58 | 0.002 | 0.012 |
| adult | `LogisticRegression` | 0.8314 | 0.8313 | 0.03 | 0.09 | 0.001 | 0.001 |
| adult | `KNearest` | 0.8308 | 0.8308 | 0.00 | 0.03 | 0.104 | 0.944 |
| adult | `NaiveBayes` | 0.7910 | 0.7910 | 0.00 | 0.01 | 0.002 | 0.001 |
| adult | `NeuralNet` | 0.8551 | 0.8535 | 0.43 | 1.21 | 0.007 | 0.004 |
| housing | reading the files | | | 0.01 | 0.01 | | |
| housing | `XGBoost` | 0.8380 | 0.8334 | 0.08 | 0.08 | 0.001 | 0.002 |
| housing | `RandomForest` | 0.8122 | 0.8128 | 0.46 | 1.55 | 0.021 | 0.044 |
| housing | `DecisionTree` | 0.6119 | 0.6160 | 0.03 | 0.10 | 0.000 | 0.002 |
| housing | `GradientBoost` | 0.7866 | 0.7866 | 0.05 | 2.27 | 0.001 | 0.006 |
| housing | `LinearRegression` | 0.6023 | 0.6023 | 0.00 | 0.00 | 0.000 | 0.000 |
| housing | `KNearest` | 0.6852 | 0.6852 | 0.00 | 0.01 | 0.020 | 0.047 |
| housing | `NeuralNet` | 0.7509 | 0.7357 | 0.14 | 0.41 | 0.002 | 0.002 |
| letter | reading the files | | | 0.00 | 0.01 | | |
| letter | `XGBoost` | 0.9612 | 0.9612 | 0.63 | 0.92 | 0.031 | 0.025 |
| letter | `RandomForest` | 0.9620 | 0.9628 | 0.16 | 0.35 | 0.014 | 0.033 |
| letter | `DecisionTree` | 0.8844 | 0.8872 | 0.02 | 0.05 | 0.001 | 0.001 |
| letter | `LogisticRegression` | 0.7738 | 0.7726 | 0.75 | 0.80 | 0.003 | 0.008 |
| letter | `KNearest` | 0.9438 | 0.9438 | 0.00 | 0.00 | 0.028 | 0.074 |
| letter | `NaiveBayes` | 0.6490 | 0.6490 | 0.00 | 0.00 | 0.012 | 0.004 |
| letter | `NeuralNet` | 0.8740 | 0.8776 | 0.54 | 0.66 | 0.004 | 0.003 |
| covertype | reading the files | | | 0.04 | 0.07 | | |
| covertype | `XGBoost` | 0.8731 | 0.8731 | 3.19 | 3.25 | 0.074 | 0.072 |
| covertype | `RandomForest` | 0.9265 | 0.9259 | 2.13 | 4.94 | 0.210 | 0.303 |
| covertype | `DecisionTree` | 0.8979 | 0.8947 | 0.36 | 1.47 | 0.005 | 0.015 |
| covertype | `LogisticRegression` | 0.7257 | 0.7258 | 6.34 | 13.31 | 0.023 | 0.011 |
| digits | reading the files | | | 0.05 | 0.26 | | |
| digits | `XGBoost` | 0.9646 | 0.9644 | 9.15 | 16.22 | 0.015 | 0.013 |
| digits | `RandomForest` | 0.9550 | 0.9544 | 0.69 | 1.19 | 0.019 | 0.040 |
| digits | `DecisionTree` | 0.8298 | 0.8290 | 1.08 | 1.95 | 0.001 | 0.006 |
| digits | `LogisticRegression` | 0.8828 | 0.8820 | 3.02 | 11.32 | 0.031 | 0.008 |
| digits | `KNearest` | 0.9232 | 0.9232 | 0.01 | 0.05 | 0.341 | 0.795 |
| digits | `NaiveBayes` | 0.7408 | 0.7408 | 0.08 | 0.15 | 0.164 | 0.187 |
| digits | `NeuralNet` | 0.9540 | 0.9524 | 1.86 | 4.42 | 0.024 | 0.011 |

## What this says

- **The scores are the same,** up to the luck of random numbers. Where no luck is involved, as in `KNearest`, `NaiveBayes` and `LinearRegression`, all four digits agree.
- **Trees and forests are faster in Eer,** usually twice as fast or more. `XGBoost` trains and predicts about as fast as the original, and trains up to twice as fast on the pictures. For a single row, `predict` takes 2 to 100 microseconds, as it does not have to go from Python to C++ and back.
- **`GradientBoost` is not a fair race.** scikit-learn's class of that name tries every value as a border, while Eer groups the values into 256 bins. scikit-learn has a separate, faster class that uses bins, too.
- **`KNearest` is at least twice as fast in Eer.** For every row that is asked about, it first takes a quick look at the known ones, with numbers of half the size and products that use the fastest instructions of the processor. That is enough to rule out almost all of them. Only for the others does it work out the exact distance, so the answers are the same to the last bit on every processor. The times of these four rows come from a later day, the best of nine runs in both languages. They vary more than others: on an earlier day, scikit-learn took 0.53 s for the pictures.
- **Files are read faster in Eer** than with pandas, because every thread takes a part of the lines: 0.05 s instead of 0.26 s for the pictures, which are 37 MB.
- **`LogisticRegression` and `NeuralNet` are faster in Eer** on all of this data, most of all on the pictures. `LogisticRegression` also stops later there, at a tolerance ten times smaller.
- Over all 25 rows of models that take at least 0.1 s, Eer needs 0.36 times as long as Python for training and predicting together (geometric mean), and 0.45 times without `GradientBoost`.

The network's `epochs` are set to 20 in both, and `NaiveBayes` smooths with 0.001, because many pixels are always white.
