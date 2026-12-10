(in-package :aoc18)

(defun cell-power-level (x y grid-id)
  (let* ((rack-id (+ x 10))
	 (power (* rack-id y)))
    (setf power (+ power grid-id))
    (setf power (* power rack-id))
    (setf power (mod (floor (/ power 100)) 10))
    (- power 5)))

(defun make-cell-grid (size grid-id)
  (let ((grid (make-array (list size size) :initial-element 0 :element-type 'fixnum)))
    (loop for y from 1 to size do
	 (loop for x from 1 to size do
	      (setf (aref grid (- y 1) (- x 1)) (cell-power-level x y grid-id))))
    grid))

(test power-level
  (is (= 4 (cell-power-level 3 5 8)))
  (is (= -5 (cell-power-level 122 79 57)))
  (is (= 0 (cell-power-level 217 196 39)))
  (is (= 4 (cell-power-level 101 153 71))))

(defun power-of (g startx starty size)
  (declare (optimize (speed 3) (safety 1))
	   (type fixnum startx starty size))
  (let ((total 0))
    (declare (type fixnum total))
    (loop for y from starty below (+ starty size) do
	 (loop for x from startx below (+ startx size) do
	      (setf total (+ total (the fixnum (aref g y x))))))
    total))

(defun find-best-power (g &optional (size 3))
  (declare (optimize (speed 3) (safety 1)))
  (let ((best-pos '(0 0))
	(best-power 0))
    (loop for y from 0 below (- (array-dimension g 0) (1- size)) do
	 (loop for x from 0 below (- (array-dimension g 1) (1- size)) do
	      (let ((pow (power-of g x y size)))
		(when (> pow best-power)
		  (setf best-pos (list x y)
			best-power pow)))))
    (list (mapcar #'1+ best-pos) best-power)))

(defun find-best-power-any-size (grid-id &optional (max 300))
  (let* ((g (make-cell-grid 300 grid-id))
	 (results (lparallel:pmap 'list
				  #'(lambda (x) (prog1  (cons x (find-best-power g x)) (format t "~a done~%" x)))
				  (alexandria:shuffle (loop for x from 1 to max collecting x)))))
    results))

(defun find-best-size-power (list)
  (let ((best-conf (list 0 0 0))
	(best-level 0))
    (loop for c in list do
	 (when (> (nth 2 c) best-level)
	   (setf best-level (nth 2 c)
		 best-conf (append (nth 1 c) (list (car c))))))
    best-conf))

(test day11-part1
  (is (equal '(21 61) (car (find-best-power (make-cell-grid 300 6042))))))

;; part 2 answer: 232,251,12
;; part 2 is slow, an 8 core old i7 it took:
;;Evaluation took:                                                                                                                              ;;   
;;  179.869 seconds of real time                                                                                                                ;;   
;;  1231.480537 seconds of total run time (1231.422145 user, 0.058392 system)                                                                   ;;   
;;  684.65% CPU                                                                                                                                 ;;   
;;  611,544,250,632 processor cycles
