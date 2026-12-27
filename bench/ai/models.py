"""The same as models.eer, with scikit-learn and the original XGBoost."""
import sys, time, warnings
import numpy as np
import pandas as pd
from sklearn import ensemble, linear_model, metrics, naive_bayes, neighbors, neural_network, preprocessing, tree
import xgboost

warnings.filterwarnings("ignore")
name = sys.argv[1]
only = sys.argv[2] if len(sys.argv) > 2 else ""
regression = name == "housing"


def seconds(work):
    start = time.perf_counter()
    result = work()
    return time.perf_counter() - start, result


def load():
    return [pd.read_csv(f"bench/ai/data/{name}-{part}.csv") for part in ("train", "test")]


time_to_load, (train, test) = seconds(load)
print(f"{name};load;{time_to_load};0;0", flush=True)
x, y = train.drop(columns="target").to_numpy(float), train["target"].to_numpy()
tx, ty = test.drop(columns="target").to_numpy(float), test["target"].to_numpy()
scaler = preprocessing.StandardScaler().fit(x)
sx, stx = scaler.transform(x), scaler.transform(tx)


def run(title, model, scaled=False):
    if only and only != title:
        return
    fit, _ = seconds(lambda: model.fit(sx if scaled else x, y))
    predict, predicted = seconds(lambda: model.predict(stx if scaled else tx))
    score = metrics.r2_score(ty, predicted) if regression else metrics.accuracy_score(ty, predicted)
    print(f"{name};{title};{fit};{predict};{score}", flush=True)


kind = "Regressor" if regression else "Classifier"
run("XGBoost", getattr(xgboost, "XGB" + kind)(n_estimators=100, learning_rate=0.3, max_depth=6, tree_method="hist"))
# Eer's forests try all features in a regression and the root of their number for classes, as here.
run("RandomForest", getattr(ensemble, "RandomForest" + kind)(n_jobs=-1, random_state=0))
run("DecisionTree", getattr(tree, "DecisionTree" + kind)(random_state=0))
if name in ("adult", "housing"):
    run("GradientBoost", getattr(ensemble, "GradientBoosting" + kind)(random_state=0))
if regression:
    run("LinearRegression", linear_model.LinearRegression())
else:
    run("LogisticRegression", linear_model.LogisticRegression(max_iter=1000), scaled=True)
if name != "covertype":
    run("KNearest", getattr(neighbors, "KNeighbors" + kind)(n_jobs=-1), scaled=True)
if name not in ("housing", "covertype"):
    run("NaiveBayes", naive_bayes.GaussianNB(var_smoothing=1e-3))
if name != "covertype":
    run("NeuralNet", getattr(neural_network, "MLP" + kind)(max_iter=20, n_iter_no_change=1000, random_state=0), scaled=True)
