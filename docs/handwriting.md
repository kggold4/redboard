# Handwriting model

Redboard runs the classifier in [recognition.rs](../src/recognition.rs) on the CPU. The weights are compiled into the Rust executable. The runtime never sends strokes to a service.

## Data and provenance

The digit examples come from MNIST by Yann LeCun, Corinna Cortes and Christopher J. C. Burges, derived from NIST data. Training used the [Keras MNIST archive](https://storage.googleapis.com/tensorflow/tf-keras-datasets/mnist.npz) with the [Keras dataset attribution](https://github.com/keras-team/keras/blob/master/keras/src/datasets/mnist.py) and [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/) notice. The letter examples come from [NIST's EMNIST Letters split](https://www.nist.gov/itl/products-and-services/emnist-dataset). See Cohen, Afshar, Tapson and van Schaik (2017), [EMNIST, an extension of MNIST to handwritten letters](https://arxiv.org/abs/1702.05373).

Only the trained weights are included. The raw datasets are excluded from source control.

## Training record

- Combine 60,000 MNIST digit images and 124,800 EMNIST Letters training images. Transpose each EMNIST image and map its labels 1–26 to indices 10–35. Indices 0–9 are MNIST digits.
- Center each 28 × 28 image using the bounding box above intensity 40, shifting by half the difference between opposite margins, rounded down. Average non-overlapping 2 × 2 cells and divide by 255.
- The offline training run used NumPy, seed 743, 196 input values, one 192-unit ReLU hidden layer and 36 output logits. Initialize weights and biases with standard normal samples scaled by the square root of 2 divided by the input dimension. Optimize softmax cross-entropy over 480 shuffled batches per epoch for 30 epochs.
- The update uses first and second moments with factors 0.9 and 0.999, summed batch gradients, no bias correction and epsilon 0.000001. The learning rate is 0.003 for 22 epochs and 0.0008 for eight more.
- [handwriting.bin](../src/handwriting.bin) contains 179,088 bytes of little-endian float32 values. Sections in order are 192 × 196 output-major weights, 192 biases, 36 × 192 output-major weights and 36 biases. Its SHA-256 is `318c1ef5581b6df546bb6f0e0e44f8c09d11e2089d2dbc8b5a98f68928a58574`.

## Evaluation and limitations

| Input from held-out test sets | Permitted outputs | Top-1 accuracy |
| --- | --- | ---: |
| 10,000 digit images | Digits | 97.91% |
| 20,800 letter images | Letters | 89.73% |
| 30,800 images combined | Mixed | 92.27% |

These measurements apply to preprocessed, isolated dataset images in the training environment. They do not measure segmentation, whole words, mouse input or recognition of sketches.

The Rust input pipeline orders strokes by row and groups overlapping horizontal intervals into characters per editable layer. A large gap starts a new word. Each character's centerlines fit into an 18-unit square with rounded ink and are sampled on a 28 × 28 mask before pooling. In letters-only mode a nearly vertical single stroke is treated as a capital I to resolve the ambiguity with lowercase L. Real handwriting can touch or overlap and unrelated sketches can share a row. The review dialog and undo history let users preserve or recover their ink.
