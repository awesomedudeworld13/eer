# Machine learning in Eer

Everything here is built in; there is nothing to import or install. The classes are written in Eer, in `std/ml_*.eer`, so you can read them and override any part.

## Load, train, judge

```java
var data = Dataset.load("tests/data/ml/small.csv", target = "kind");
print(data);                                       // the size and the first rows

var parts = data.split(0.8);                       // 80 % to train on, the rest to test on
var model = new RandomForest(trees = 200);
model.fit(parts.train);
print(model.score(parts.test));                    // accuracy, or R² if the target is a number
print(model.predict(parts.test));
print(model.predictProba(parts.test));             // the probability of every class
print(model.predict(parts.test.x.row(0)));            // for a single row; the features one by one work, too
```

A target of text gives a classification, a target of numbers a regression. For classes that are written as numbers, such as 0 and 1, call `data.withClasses()`. Columns of text become codes by themselves, and empty cells count as missing.

Data does not have to come from a file:

```java
double[][] x = {{1, 2}, {2, 1}, {3, 5}, {4, 3}};
double[] y = {5, 4, 13, 10};
var model = new LinearRegression();
model.fit(x, y);
print(model.coefficients, model.intercept);
```

The type of the target says what it means. `double`s are numbers to predict, `int`s are classes from 0 on, and texts are classes with names:

```java
double[][] flowers = {{1.4, 0.2}, {1.3, 0.3}, {4.7, 1.4}, {4.5, 1.5}, {6.0, 2.5}, {5.9, 2.1}};
int[] kinds = {0, 0, 1, 1, 2, 2};
var forest = new RandomForest(trees = 50);
forest.fit(flowers, kinds);
print(forest.predict(flowers), forest.score(flowers, kinds));

String[] names = {"setosa", "setosa", "versicolor", "versicolor", "virginica", "virginica"};
forest.fit(flowers, names);
print(forest.predictName(1.5, 0.2));               // setosa
print(forest.predictNames(flowers));
```

`int`s with gaps, such as prices, are refused with an explanation, because they are hardly ever classes. `LinearRegression` and `Lasso` know no classes, so there `int`s are ordinary numbers.

## Look at the data, and at the result

```java
print(data.describe());                            // missing, smallest, middle, average and largest values
print(data["a"], data["a"].max());                 // one column
for (Row row : data) if (row["a"] > 2) print(row["a"], row["b"]);

var parts = data.split(0.8);
var model = new RandomForest();
model.fit(parts.train);
print(model.report(parts.test));                   // precision, recall and F1 of every class
data.save("copy.csv", target = "kind");            // for a spreadsheet, or for load()
```

## Shape the data with lambdas

```java
var adults = data
    .filter(row -> row["a"] > 0)
    .withFeature("ratio", row -> row["a"] / (1 + Math.abs(row["b"])))
    .withoutFeature("flag");
print(adults);
```

## Missing values

Trees, forests and boosters deal with empty cells by themselves. The other models need complete rows:

```java
var parts = data.split(0.8);
var train = parts.train.fillMissing();             // the mean of the column, or its most common text
var test = parts.test.fillMissing(parts.train);    // the same values, not those of the test data
var near = new KNearest();
near.fit(train);
print(near.score(test));

print(data.withoutMissing().rows(), data.rows());  // or leave those rows out
```

## Models

| Class | For | Main settings and their defaults |
|---|---|---|
| `DecisionTree` | both | `maxDepth = 0` (no limit), `minSamplesLeaf = 1`, `criterion = "gini"` |
| `RandomForest` | both | `trees = 100`, `maxFeatures = 0` (automatic), `outOfBag = false` |
| `GradientBoost` | both | `rounds = 100`, `learningRate = 0.1`, `maxDepth = 3`, `subsample = 1` |
| `XGBoost` | both | `rounds = 100`, `learningRate = 0.3`, `maxDepth = 6`, `lambda = 1`, `alpha = 0`, `gamma = 0` |
| `LinearRegression` | numbers | `ridge = 0` |
| `Lasso` | numbers | `alpha = 1` |
| `LogisticRegression` | classes | `l2 = 1` |
| `KNearest` | both | `k = 5`, `weighted = false` |
| `NaiveBayes` | classes | `smoothing = 1e-9` |
| `NeuralNet` | both | `hidden = {100}`, `activation = "relu"`, `epochs = 200`, `learningRate = 0.001` |
| `KMeans` | groups | `clusters = 8`, `restarts = 10` |
| `PCA` | fewer features | `components = 0` (all) |

Settings are fields. Name them after `new`, or set them later: `model.maxDepth = 4`.

## Control the training with lambdas

Every step of `GradientBoost` and `XGBoost` can be replaced:

| Setting | Lambda | What it decides |
|---|---|---|
| `loss` | `(y, p) -> ...` | what is minimised; Eer finds the exact derivatives |
| `gradient`, `hessian` | `(y, p) -> ...` | the derivatives, if you would rather give them yourself |
| `learningRate` | `round -> ...` | the size of the steps, or just a number |
| `weight` | `row -> ...` | how much a row counts |
| `gain` | `(gl, hl, gr, hr) -> ...` | how good a split is |
| `leafValue` | `(g, h) -> ...` | what a leaf predicts |
| `metric` | `(y, predictions) -> ...` | how the error is measured |
| `onRound` | `(round, train) -> ...` or `(round, train, valid) -> ...` | anything you want to do after a round |
| `stopWhen` | the same, giving `true` or `false` | when to stop |

`y` is the target, and `p` the raw prediction: for two classes, the log-odds of class 1. `g` and `h` are the sums of the first and second derivatives of the loss over the rows on one side.

```java
var parts = data.withoutFeature("kind").split(0.75);
var model = new XGBoost(
    rounds = 300,
    learningRate = round -> 0.2 * Math.pow(0.99, round),
    loss = (y, p) -> {
        var error = p - y;
        return error < 0 ? 3 * error * error : error * error;      // too low is three times as bad
    },
    weight = row -> row["a"] > 1 ? 2.0 : 1.0,
    validation = parts.test,
    patience = 20,                                                  // stop after 20 rounds without progress
    onRound = (round, train, valid) -> {
        if (round % 10 == 0) print(round, train, valid);
    });
model.fit(parts.train);
print("best round:", model.bestRound, "error:", model.bestError);
```

Trees and forests take `weight`, `gain` and `leafValue`. A `NeuralNet` takes `loss`, `learningRate`, `onEpoch` and `stopWhen`, and its activation can be a formula:

```java
var net = new NeuralNet(
    hidden = {32, 16},
    activation = x -> x / (1 + Math.exp(-x)),
    loss = (y, p) -> Math.log(Math.cosh(p - y)),
    learningRate = epoch -> 0.01 / (1 + 0.02 * epoch));
net.fit(data.withoutFeature("d"));                 // this model needs complete rows
```

## Change a model for good

Each lambda has a method behind it. Override that method to make a model of your own:

```java
/// Never predicts more than `limit` per round.
class CappedBoost extends XGBoost {
    double limit = 0.5;

    double leafOutput(double g, double h) {
        return Math.clamp(super.leafOutput(g, h), -limit, limit);
    }

    boolean afterRound(int round) {
        if (round % 50 == 0) print("round", round, trainError());
        return super.afterRound(round);
    }
}

void main() {
    var data = Dataset.load("tests/data/ml/small.csv", target = "value");
    var model = new CappedBoost(limit = 0.2, rounds = 100);
    model.fit(data);
    print(model.score(data));
}
```

A new kind of model extends `Model`. It then works with datasets, cross-validation and parameter search as well:

```java
class AlwaysTheMean extends Model {
    double mean;

    void fit(Matrix x, double[] y, int classes) {
        begin(x, y, classes);
        mean = Arrays.stream(y).average().orElse(0);
    }

    double[] predictValues(Matrix x) {
        var all = new double[x.rows];
        Arrays.fill(all, mean);
        return all;
    }
}

void main() {
    var data = Dataset.load("tests/data/ml/small.csv", target = "value");
    print(CrossValidation.scores(data, 5, () -> new AlwaysTheMean()));
}
```

## Find good settings

```java
print(CrossValidation.scores(data, 5, () -> new XGBoost(maxDepth = 3)));

var search = new GridSearch(p -> new XGBoost(
    maxDepth = p.getInt("maxDepth"),
    learningRate = p.get("learningRate")));
search.add("maxDepth", 2, 4);
search.add("learningRate", 0.1, 0.3);
var best = search.fit(data);
print(search.best, search.bestScore, best);
```

## See which features matter

```java
var parts = data.split(0.8);
var forest = new RandomForest();
forest.fit(parts.train);
for (var e : forest.importance().entrySet()) print(e.getKey(), round(e.getValue(), 3));  // the most important one first

print(forest.importance(parts.test));              // works for every kind of model
```

`importance()` of trees, forests and boosters adds up what the splits of the training gained; all together make 1. `importance(test)` shuffles one feature after the other and measures how far the score drops. A number near 0 means that the model does as well without the feature. `importances()` gives the numbers of the trees as an array in the order of the features.

## Save models, and keep the best one

`expModel` saves a trained model in the folder where the program runs. The file gets the name of the variable:

```java
var forest = new RandomForest(trees = 50);
forest.fit(data);

expModel(forest);                                // forest.json, which people can read
expModel(forest, "bin");                         // forest.bin: smaller, and much faster to load
expModel(forest, name = "models/houses");        // models/houses.json; creates the folder

RandomForest again = loadModel("models/houses");
print(again.predict(data.x)[0]);
Model any = loadModel("models/houses");          // if it does not matter which kind it is
```

`loadModel` works in this program or in another one. The loaded model predicts exactly the same, and still knows the names of the features and classes.

`expBest` compares first. It scores the new model and the saved one on the same test data, and replaces the file only if the new one is better. So one can try settings again and again, and the file always has the best model so far:

```java
var parts = data.split(0.8);
var boost = new XGBoost(rounds = 200);
boost.fit(parts.train);
if (expBest(boost, parts.test)) print("a new record:", boost.score(parts.test));
else print("the saved one is still better");
```

The score is the accuracy for classes and R² for numbers. A lambda sets another one; the higher, the better, so an error gets a minus. The saved model may be of another kind, for which `name` is useful. `bestModel` compares models that are in memory:

```java
var parts = data.split(0.8);
var boost = new XGBoost();
var forest = new RandomForest();
boost.fit(parts.train);
forest.fit(parts.train);

Model best = bestModel(parts.test, boost, forest);
expBest(best, m -> -Metrics.rmse(parts.test.y, m.predict(parts.test.x)), name = "best");
```

Use rows for the test that the model was not trained with, and always the same ones. `split` does that, as long as its `seed` stays the same.

`PCA`, `KMeans` and `StandardScaler` can be saved, too. They, and classes of your own, are loaded into a new object: `loadModel("pca", new PCA())`. Fields that a subclass adds are saved by `store`, which works in both directions:

```java
class CarefulForest extends RandomForest {
    double margin = 0.1;

    public void store(ModelFile file) {
        super.store(file);
        file.item("margin", margin);
    }
}

var careful = new CarefulForest(margin = 0.2);
careful.fit(data);
expModel(careful);
CarefulForest again = loadModel("careful", new CarefulForest());
```

No file can hold a lambda. Most of them only matter for training, so the loaded model predicts well without them. A `distance` for `KNearest` or an `activation` for `NeuralNet` is needed for predictions; then `loadModel` asks for an object that has it: `loadModel("near", new KNearest(distance = (a, b) -> ...))`.

## Matrices

A `Matrix` holds `double`s, and does what NumPy does with the usual operators:

```java
Matrix a = {{1, 2}, {3, 4}};
Matrix b = {{0.5, 0}, {0, 2}};
double[] v = {1, 2};

print(a * b);                                      // the matrix product
print(a * v);                                      // [5.0, 11.0]
print(a + b, a - 1, a * 2, a.mul(b));              // number by number; mul multiplies that way
print(a[0, 1], a.row(0), a.column(1));             // 2.0 [1.0, 2.0] [2.0, 4.0]
a[0, 1] = 5;
print(a.map(x -> x * x), a.transpose());
print(a.inverse(), a.determinant(), a.solve(v));   // a.solve(v) is the x with a * x = v
print(a.sum(), a.mean(), a.max(), a.min());        // of every column
print(dot(v, v), mean(v));                         // 5.0 1.5

var zeros = new Matrix(2, 3);
var one = Matrix.identity(3);
var some = Matrix.random(2, 3);                    // from 0 to 1; with a seed the same every time
```

## Use all processors

Forests, boosters, neural networks, `LogisticRegression`, `KNearest`, `KMeans` and matrix products share their work among all processors. The products and distances also use the widest vectors that the processor has, up to 8 numbers at once with AVX-512. `KNearest` rules out most rows with a quick look and works out the exact distance only for the rest. A program finds out what the processor can do when it runs, so it needs no special option. The results do not depend on how many processors there are, and products and distances are the same to the last bit on every kind of processor. Your lambdas for the loss, the learning rate or what happens after a round still run on one thread, one after another. Only `gain` and `leafValue` can be called from several threads, by a `RandomForest` and by boosters with more than two classes, whose trees grow at the same time. So these two should do nothing but compute, and the same goes for methods that a subclass overrides.

Searches train one model after another, unless you ask for more:

```java
print(CrossValidation.scores(data, 5, () -> new XGBoost(maxDepth = 3), parallel = true));

var many = new GridSearch(p -> new RandomForest(trees = 20, maxDepth = p.getInt("maxDepth")), parallel = true);
many.add("maxDepth", 2, 4, 6);
print(many.fit(data).score(data));
```

[`multithread`](threads.md#multithread) does the same for your own code:

```java
double[] squares = new double[1000];
multithread(squares.length, i -> { squares[i] = i * i; });
print(multithread(4, i -> "part " + i));

Parallel.threads = 2;                              // for all of the above; 0 means all processors
```

## Derivatives anywhere

`Dual` numbers carry their first and second derivative along, and work with operators and the functions of `Math`:

```java
var x = Dual.variable(2);
var y = x * x * x + Math.sin(x);
print(y.value, y.slope, y.bend);
```
