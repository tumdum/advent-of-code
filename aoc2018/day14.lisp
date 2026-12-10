(in-package :aoc18)

(defparameter *t* #(t t t t t t t t t t
		    #(1 0) #(1 1) #(1 2) #(1 3) #(1 4)
		    #(1 5) #(1 6) #(1 7) #(1 8) #(1 8) #(1 9)))

(declaim (inline number-to-list))
(defun number-to-list (n &optional tail (len 0))
  (declare (optimize (speed 3) (safety 1))
	   (type fixnum n len))
  (when (< n 10)
    (return-from number-to-list (values (cons n tail) (1+ len))))
  (when (< n 20)
    (let ((tt (elt *t* n)))
      (assert (= 2 (length tt)))
      (return-from number-to-list (values
				   (cons (aref tt 0) (cons (aref tt 1) tail)) (the fixnum (+ len 2))))))
  (break))



(declaim (inline gen-new-recipies))
(defun gen-new-recipies (current idxs)
  (declare (optimize (speed 3) (safety 1)))
  (number-to-list (apply #'+ (mapcar #'(lambda (idx) (aref current idx)) idxs))))

(declaim (inline new-score-pos))
(defun new-score-pos (its-pos score-len scores)
  (declare (optimize (speed 3) (safety 1))
	   (type fixnum its-pos score-len)
	   (type (array fixnum) scores))
  (mod (+ 1 its-pos (aref scores its-pos)) score-len))

(defun gen-recipies (recipies current-idxs)
  (declare (optimize (speed 3) (safety 1) (compilation-speed 0)))
  (multiple-value-bind (new-recipies new-rec-len) (gen-new-recipies recipies current-idxs)
    (declare (dynamic-extent new-recipies))
    (let* ((new-len (+ (the fixnum (length recipies)) (the fixnum new-rec-len)))
	   (new-idxs (mapcar #'(lambda (p) (new-score-pos p new-len recipies)) current-idxs)))
      (loop for r in new-recipies do
	   (vector-push-extend r recipies))
      (values recipies new-idxs))))

(defun solve-day14-part1 (min-len)
  (let* ((rec (make-array 2 :initial-contents '(3 7) :fill-pointer 2 :element-type 'fixnum))
	 (idx '(0 1))
	 (len (+ min-len 10)))
    (loop do
	 (multiple-value-bind (nrec nidx) (gen-recipies rec idx)
	   (setf rec nrec
		 idx nidx))
	 (when (> (length rec) len)
	   (return-from solve-day14-part1 (apply #'concatenate 'string
					    (loop for s across (subseq rec min-len len) collecting (format nil "~a" s))))))))

(test day14-part1
  (is (string-equal "1052903161" (solve-day14-part1 440231))))

(defun solve-day14-part2 (needle)
  (declare (optimize (speed 3) (safety 1) (compilation-speed 0)))
  (let* ((rec (make-array 20000000 :fill-pointer 2 :element-type 'fixnum))
	 (idx '(0 1))
	 (needlev (make-array (length needle) :element-type 'fixnum :initial-contents needle))
	 (needle-len (length needlev)))
    (declare (type vector rec)
	     (type vector needlev))
    (setf (aref rec 0) 3
	  (aref rec 1) 7)
    (loop do
	 (let ((old-len (length rec)))
	   (multiple-value-bind (nrec nidx) (gen-recipies rec idx)
	     (setf rec nrec
		   idx nidx))
	   (let ((pos (search needlev rec :start2 (max 0 (- old-len needle-len)))))
	     (when pos
	       (return-from solve-day14-part2 pos)))))))

(test day14-part2
  (is (= 20165504 (solve-day14-part2 '(4 4 0 2 3 1)))))
