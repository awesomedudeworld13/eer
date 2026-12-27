"""Downloads public datasets and writes them as numbers, in the same split for every language."""
import gzip, io, pathlib, urllib.request, zipfile
import numpy as np
import pandas as pd

UCI = "https://archive.ics.uci.edu/static/public/"
DATA = pathlib.Path(__file__).parent / "data"


def fetch(url):
    kept = DATA / "raw" / url.rsplit("/", 1)[1]
    if not kept.exists():
        kept.parent.mkdir(parents=True, exist_ok=True)
        print("downloading", url, flush=True)
        with urllib.request.urlopen(url, timeout=300) as answer:
            kept.write_bytes(answer.read())
    return kept


def adult():
    """Does someone earn more than 50,000 dollars a year? Words become codes; an empty one is a code, too."""
    names = ("age work weight education years marital occupation relation race sex gain loss hours country target").split()
    with zipfile.ZipFile(fetch(UCI + "2/adult.zip")) as z:
        train = pd.read_csv(z.open("adult.data"), names=names, skipinitialspace=True)
        test = pd.read_csv(z.open("adult.test"), names=names, skipinitialspace=True, skiprows=1)
    test["target"] = test["target"].str.rstrip(".")
    both = pd.concat([train, test], ignore_index=True)
    for name in names:
        if both[name].dtype.kind not in "if":
            both[name] = both[name].astype("category").cat.codes
    return both


def housing():
    """What does a house in this part of California cost, in 100,000 dollars?"""
    import tarfile
    with tarfile.open(fetch("https://ndownloader.figshare.com/files/5976036")) as t:
        a = np.loadtxt(t.extractfile("CaliforniaHousing/cal_housing.data"), delimiter=",")
    # As in scikit-learn: averages per household.
    lon, lat, age, rooms, bedrooms, people, homes, income, value = a.T
    return pd.DataFrame(dict(income=income, age=age, rooms=rooms / homes, bedrooms=bedrooms / homes, people=people,
                             occupants=people / homes, lat=lat, lon=lon, target=value / 100000))


def letter():
    """Which of the 26 letters is this? 16 measurements of its picture."""
    with zipfile.ZipFile(fetch(UCI + "59/letter+recognition.zip")) as z:
        a = pd.read_csv(z.open("letter-recognition.data"), header=None)
    x = a.iloc[:, 1:].copy()
    x.columns = [f"x{i}" for i in range(16)]
    x["target"] = a[0].map(lambda c: ord(c) - 65)
    return x


def covertype():
    """Which kind of forest grows here? 200,000 of the 581,012 rows."""
    with zipfile.ZipFile(fetch(UCI + "31/covertype.zip")) as z:
        a = pd.read_csv(io.BytesIO(gzip.decompress(z.read("covtype.data.gz"))), header=None)
    a.columns = [f"x{i}" for i in range(54)] + ["target"]
    a["target"] -= 1
    return a.sample(200_000, random_state=1)


def digits():
    """Which digit is on this picture? 28 x 28 pixels, MNIST; 20,000 of the 70,000 pictures."""
    z = np.load(fetch("https://storage.googleapis.com/tensorflow/tf-keras-datasets/mnist.npz"))
    x = np.concatenate([z["x_train"], z["x_test"]]).reshape(-1, 784)
    a = pd.DataFrame(x, columns=[f"x{i}" for i in range(784)])
    a["target"] = np.concatenate([z["y_train"], z["y_test"]])
    return a.sample(20_000, random_state=1)


for make in (adult, housing, letter, covertype, digits):
    name = make.__name__
    if (DATA / f"{name}-test.csv").exists():
        continue
    rows = make().sample(frac=1, random_state=7)
    cut = len(rows) * 3 // 4
    rows[:cut].to_csv(DATA / f"{name}-train.csv", index=False)
    rows[cut:].to_csv(DATA / f"{name}-test.csv", index=False)
    print(f"{name}: {cut} rows to train, {len(rows) - cut} to test, {rows.shape[1] - 1} features", flush=True)
