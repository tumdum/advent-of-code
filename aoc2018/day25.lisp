(in-package :aoc18)

(defstruct p4
  (x 0 :type fixnum)
  (y 0 :type fixnum)
  (z 0 :type fixnum)
  (w 0 :type fixnum))

(defun p4-m-dist (p1 p2)
  (+ (abs (- (p4-x p1) (p4-x p2)))
     (abs (- (p4-y p1) (p4-y p2)))
     (abs (- (p4-z p1) (p4-z p2)))
     (abs (- (p4-w p1) (p4-w p2)))))

(defun parse-p4 (line)
  (cl-ppcre:register-groups-bind ((#'parse-integer x y z w)) ("(.*),(.*),(.*),(.*)" line)
    (make-p4 :x x :y y :z z :w w)))

(defun make-single-constelation (p)
  (let ((c (make-hash-table :test #'equalp)))
    (setf (gethash p c) t)
    c))

(defun read-day25-input (path)
  (let ((l (mapcar #'make-single-constelation (mapcar #'parse-p4 (read-lines path))))
	(set (make-hash-table :test #'equalp)))
    (loop for c in l do
	 (setf (gethash c set) t))
    set))

(defun print-constelation (c)
  (format t "constelation of size ~a:~%" (hash-table-count c))
  (loop for p being the hash-key of c do
       (format t "  ~a~%" p))
  (format t "~%"))

(defun print-constelations (set)
  (loop for c being the hash-key of set do
       (loop for p being the hash-key of c do
	    (format t "~a" p))
       (format t "~%")))

(defun in-constelation (p1 p2)
  (<= (p4-m-dist p1 p2) 3))

(defun in-same-constelation (c1 c2)
  (loop for p1 being the hash-key of c1 do
       (loop for p2 being the hash-key of c2 do
	    (when (in-constelation p1 p2)
	      ;(format t "~a ~a close ~a~%" p1 p2 (p4-m-dist p1 p2))
	      (return-from in-same-constelation t)))))

(defun merge-constelations (c1 c2)
  (let ((c (make-hash-table :test #'equalp)))
    (loop for p being the hash-keys of c1 do
	 (setf (gethash p c) t))
    (loop for p being the hash-keys of c2 do
	 (setf (gethash p c) t))
    c))

(defun find-all-in (con all)

  (let ((rest (alexandria:copy-hash-table all))
	(current (alexandria:copy-hash-table con))
	(prev-size 0))
    (loop while (/= prev-size (hash-table-count current)) do
	 (setf prev-size (hash-table-count current))
	 (let ((new-rest (make-hash-table :test #'equalp)))
	   (loop for c being the hash-keys of rest do
		(if (in-same-constelation current c)
		    (setf current (merge-constelations current c))
		    (setf (gethash c new-rest) t)))
	   (setf rest new-rest)))
    (values current rest)))

(defun find-all-constelations (in)
  (let ((ret (make-hash-table :test #'equalp))
	(rest (alexandria:copy-hash-table in)))
    (loop while (> (hash-table-count rest) 0) do
	 (block tmp
	   (loop for c being the hash-key of rest do
		(multiple-value-bind (c r) (find-all-in c rest)
		  (setf (gethash c ret) t
			rest r)
		  (return-from tmp)))))
    ret))

(test day25
  (is (= 367 (hash-table-count (find-all-constelations (read-day25-input "day25.input"))))))
