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
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| adult | reading the files | | | 0.02 | 0.02 | | |
| adult | `XGBoost` | 0.8736 | 0.8741 | 0.12 | 0.11 | 0.01 | 0.00 |
| adult | `RandomForest` | 0.8588 | 0.8600 | 0.27 | 0.70 | 0.04 | 0.05 |
| adult | `DecisionTree` | 0.8117 | 0.8126 | 0.02 | 0.12 | 0.00 | 0.00 |
| adult | `GradientBoost` | 0.8678 | 0.8683 | 0.10 | 2.67 | 0.01 | 0.01 |
| adult | `LogisticRegression` | 0.8314 | 0.8313 | 0.04 | 0.09 | 0.00 | 0.00 |
| adult | `KNearest` | 0.8308 | 0.8308 | 0.00 | 0.03 | 0.34 | 0.73 |
| adult | `NaiveBayes` | 0.7910 | 0.7910 | 0.00 | 0.01 | 0.00 | 0.00 |
| adult | `NeuralNet` | 0.8551 | 0.8535 | 0.47 | 1.28 | 0.01 | 0.01 |
| housing | reading the files | | | 0.01 | 0.01 | | |
| housing | `XGBoost` | 0.8380 | 0.8334 | 0.09 | 0.10 | 0.00 | 0.00 |
| housing | `RandomForest` | 0.8122 | 0.8128 | 0.47 | 1.69 | 0.03 | 0.06 |
| housing | `DecisionTree` | 0.6119 | 0.6160 | 0.03 | 0.10 | 0.00 | 0.00 |
| housing | `GradientBoost` | 0.7866 | 0.7866 | 0.05 | 2.32 | 0.00 | 0.01 |
| housing | `LinearRegression` | 0.6023 | 0.6023 | 0.00 | 0.00 | 0.00 | 0.00 |
| housing | `KNearest` | 0.6852 | 0.6852 | 0.00 | 0.01 | 0.06 | 0.06 |
| housing | `NeuralNet` | 0.7509 | 0.7357 | 0.15 | 0.43 | 0.00 | 0.00 |
| letter | reading the files | | | 0.01 | 0.01 | | |
| letter | `XGBoost` | 0.9612 | 0.9612 | 0.86 | 1.33 | 0.12 | 0.04 |
| letter | `RandomForest` | 0.9620 | 0.9628 | 0.22 | 0.43 | 0.03 | 0.05 |
| letter | `DecisionTree` | 0.8844 | 0.8872 | 0.02 | 0.05 | 0.00 | 0.00 |
| letter | `LogisticRegression` | 0.7738 | 0.7726 | 1.00 | 1.20 | 0.00 | 0.00 |
| letter | `KNearest` | 0.9438 | 0.9438 | 0.00 | 0.00 | 0.08 | 0.15 |
| letter | `NaiveBayes` | 0.6490 | 0.6490 | 0.00 | 0.01 | 0.01 | 0.00 |
| letter | `NeuralNet` | 0.8740 | 0.8776 | 0.59 | 0.72 | 0.01 | 0.00 |
| covertype | reading the files | | | 0.26 | 0.10 | | |
| covertype | `XGBoost` | 0.8731 | 0.8731 | 3.79 | 5.02 | 0.25 | 0.08 |
| covertype | `RandomForest` | 0.9265 | 0.9259 | 2.57 | 5.39 | 0.39 | 0.33 |
| covertype | `DecisionTree` | 0.8979 | 0.8947 | 0.36 | 1.50 | 0.00 | 0.01 |
| covertype | `LogisticRegression` | 0.7257 | 0.7258 | 7.14 | 16.74 | 0.02 | 0.01 |
| digits | reading the files | | | 0.42 | 0.26 | | |
| digits | `XGBoost` | 0.9646 | 0.9644 | 9.60 | 19.31 | 0.04 | 0.01 |
| digits | `RandomForest` | 0.9550 | 0.9544 | 0.67 | 1.35 | 0.02 | 0.05 |
| digits | `DecisionTree` | 0.8298 | 0.8290 | 1.10 | 1.94 | 0.00 | 0.01 |
| digits | `LogisticRegression` | 0.8828 | 0.8820 | 3.48 | 11.73 | 0.03 | 0.01 |
| digits | `KNearest` | 0.9232 | 0.9232 | 0.01 | 0.05 | 0.97 | 0.94 |
| digits | `NaiveBayes` | 0.7408 | 0.7408 | 0.08 | 0.13 | 0.16 | 0.16 |
| digits | `NeuralNet` | 0.9540 | 0.9524 | 2.05 | 4.22 | 0.03 | 0.01 |

## What this says

- **The scores are the same,** up to the luck of random numbers. Where no luck is involved, as in `KNearest`, `NaiveBayes` and `LinearRegression`, all four digits agree.
- **Trees and forests are faster in Eer,** usually twice as fast or more. `XGBoost` trains as fast as the original on small data and up to twice as fast on data with many classes. It predicts more slowly, though: 0.25 s instead of 0.08 s for the 50,000 rows of covertype.
- **`GradientBoost` is not a fair race.** scikit-learn's class of that name tries every value as a border, while Eer groups the values into 256 bins. scikit-learn has a separate, faster class that uses bins, too.
- **`KNearest` on pictures takes about as long.** In other runs, Eer needed up to 1.4 s and scikit-learn from 0.6 to 1.0 s. scikit-learn's matrix code uses fused multiply-adds, which are faster. Eer does without them, because they would make the last digits depend on the processor.
- **`LogisticRegression` and `NeuralNet` are faster in Eer** on all of this data, most of all on the pictures. `LogisticRegression` also stops later there, at a tolerance ten times smaller.
- Over all 27 rows of models that take at least 0.1 s, Eer needs 0.41 times as long as Python for training and predicting together (geometric mean), and 0.50 times without `GradientBoost`.

The network's `epochs` are set to 20 in both, and `NaiveBayes` smooths with 0.001, because many pixels are always white.
