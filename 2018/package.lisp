(defpackage :aoc18
  (:use #:cl #:1am #:metabang.cl-containers)
  (:import-from :alexandria :when-let*))

(setf lparallel:*kernel* (lparallel:make-kernel 8))
