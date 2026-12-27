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
| adult | `XGBoost` | 0.8736 | 0.8741 | 0.25 | 0.13 | 0.01 | 0.01 |
| adult | `RandomForest` | 0.8588 | 0.8600 | 0.32 | 0.86 | 0.05 | 0.08 |
| adult | `DecisionTree` | 0.8117 | 0.8126 | 0.03 | 0.13 | 0.00 | 0.00 |
| adult | `GradientBoost` | 0.8678 | 0.8683 | 0.16 | 2.84 | 0.01 | 0.01 |
| adult | `LogisticRegression` | 0.8314 | 0.8313 | 0.04 | 0.09 | 0.00 | 0.00 |
| adult | `KNearest` | 0.8308 | 0.8308 | 0.00 | 0.08 | 0.81 | 0.92 |
| adult | `NaiveBayes` | 0.7910 | 0.7910 | 0.00 | 0.01 | 0.00 | 0.00 |
| adult | `NeuralNet` | 0.8551 | 0.8535 | 1.35 | 1.31 | 0.01 | 0.01 |
| housing | reading the files | | | 0.01 | 0.01 | | |
| housing | `XGBoost` | 0.8380 | 0.8334 | 0.18 | 0.11 | 0.00 | 0.00 |
| housing | `RandomForest` | 0.8122 | 0.8128 | 0.55 | 1.96 | 0.04 | 0.06 |
| housing | `DecisionTree` | 0.6119 | 0.6160 | 0.03 | 0.10 | 0.00 | 0.00 |
| housing | `GradientBoost` | 0.7866 | 0.7866 | 0.06 | 2.41 | 0.00 | 0.01 |
| housing | `LinearRegression` | 0.6023 | 0.6023 | 0.00 | 0.00 | 0.00 | 0.00 |
| housing | `KNearest` | 0.6852 | 0.6852 | 0.00 | 0.01 | 0.09 | 0.05 |
| housing | `NeuralNet` | 0.7509 | 0.7357 | 0.44 | 0.57 | 0.01 | 0.00 |
| letter | reading the files | | | 0.01 | 0.01 | | |
| letter | `XGBoost` | 0.9612 | 0.9612 | 0.94 | 1.28 | 0.09 | 0.04 |
| letter | `RandomForest` | 0.9620 | 0.9628 | 0.18 | 0.43 | 0.03 | 0.04 |
| letter | `DecisionTree` | 0.8844 | 0.8872 | 0.02 | 0.05 | 0.00 | 0.00 |
| letter | `LogisticRegression` | 0.7738 | 0.7726 | 1.49 | 1.21 | 0.00 | 0.00 |
| letter | `KNearest` | 0.9438 | 0.9438 | 0.00 | 0.00 | 0.20 | 0.14 |
| letter | `NaiveBayes` | 0.6490 | 0.6490 | 0.00 | 0.01 | 0.01 | 0.01 |
| letter | `NeuralNet` | 0.8740 | 0.8776 | 1.22 | 0.80 | 0.01 | 0.00 |
| covertype | reading the files | | | 0.34 | 0.09 | | |
| covertype | `XGBoost` | 0.8731 | 0.8731 | 4.83 | 4.92 | 0.28 | 0.13 |
| covertype | `RandomForest` | 0.9265 | 0.9259 | 2.80 | 6.41 | 0.47 | 0.38 |
| covertype | `DecisionTree` | 0.8979 | 0.8947 | 0.38 | 1.55 | 0.00 | 0.02 |
| covertype | `LogisticRegression` | 0.7257 | 0.7258 | 16.03 | 17.40 | 0.03 | 0.01 |
| digits | reading the files | | | 0.50 | 0.30 | | |
| digits | `XGBoost` | 0.9646 | 0.9644 | 18.47 | 27.09 | 0.06 | 0.02 |
| digits | `RandomForest` | 0.9550 | 0.9544 | 0.98 | 1.58 | 0.04 | 0.05 |
| digits | `DecisionTree` | 0.8298 | 0.8290 | 1.14 | 2.00 | 0.00 | 0.01 |
| digits | `LogisticRegression` | 0.8826 | 0.8820 | 17.48 | 10.94 | 0.04 | 0.01 |
| digits | `KNearest` | 0.9232 | 0.9232 | 0.02 | 0.07 | 4.33 | 0.61 |
| digits | `NaiveBayes` | 0.7408 | 0.7408 | 0.08 | 0.15 | 0.17 | 0.18 |
| digits | `NeuralNet` | 0.9540 | 0.9524 | 4.74 | 4.46 | 0.05 | 0.01 |

## What this says

- **The scores are the same,** up to the luck of random numbers. Where no luck is involved, as in `KNearest`, `NaiveBayes` and `LinearRegression`, all four digits agree.
- **Trees and forests are faster in Eer,** usually more than twice as fast. `XGBoost` is as fast as the original or faster on larger data with several classes, and slower on small data: 0.25 s instead of 0.13 s.
- **`GradientBoost` is not a fair race.** scikit-learn's class of that name tries every value as a border, while Eer groups the values into 256 bins. scikit-learn has a separate, faster class that uses bins, too.
- **`KNearest` on pictures is much slower in Eer:** 4.3 s instead of 0.6 s. With hundreds of features, scikit-learn uses hand-written matrix code for the exact processor.
- **`LogisticRegression` works more precisely in Eer,** ten times and more, which costs time on the digits. Set to the same precision, scikit-learn took 57 s there and Eer 28 s.
- Over all 27 rows of models that take at least 0.1 s, Eer needs 0.64 times as long as Python for training and predicting together (geometric mean), and 0.80 times without `GradientBoost`.

The network's `epochs` are set to 20 in both, and `NaiveBayes` smooths with 0.001, because many pixels are always white.
