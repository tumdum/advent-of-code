(in-package :aoc18)

(defparameter *up* (make-cord :x 0 :y -1))

(defun geo-index (cord target depth)
  (when (or (equalp cord (make-cord :x 0 :y 0)) (equalp cord target))
    (return-from geo-index 0))
  (when (= 0 (cord-y cord))
    (return-from geo-index (* 16807 (cord-x cord))))
  (when (= 0 (cord-x cord))
    (return-from geo-index (* 48271 (cord-y cord))))
  (* (erosion (move-coord cord *left*) target depth)
     (erosion (move-coord cord *up*) target depth)))

(fare-memoization:define-memo-function (erosion :table (make-hash-table :test #'equalp)) (cord target depth)
  (mod (+ (geo-index cord target depth) depth) 20183))

(defun cave-risk (start target depth)
  (let ((sum 0))
    (loop for y from (cord-y start) to (cord-y target) do
	 (loop for x from (cord-x start) to (cord-x target) do
	      (incf sum (mod (erosion (make-cord :x x :y y) target depth) 3))))
    sum))

(test day22-part1
  (is (= 11843 (cave-risk (make-cord) (make-cord :x 14 :y 785) 4080))))

(defun terrain (cord target depth)
  (case (mod (erosion cord target depth) 3)
    (0 'rocky)
    (1 'wet)
    (2 'narrow)))

(defun equipment-allowed (terrain)
  (case terrain
    (rocky '(climbing torch))
    (wet '(climbing neither))
    (narrow '(torch neither))))

(defun pos-in-range (p max)
  (with-slots (x y) p
    (and (>= x 0) (>= y 0) (< y max) (< x max))))

(defun neighbour-caves (pos max)
  (remove-if-not #'(lambda (p) (pos-in-range p max)) (mapcar #'(lambda (dir) (move-coord pos dir)) *ent-neighbours*)))

(defun move-cost (from-eq to-eq)
  (if (eql from-eq to-eq) 1 7))

(defun transfer-caves (from-ter to-ter)
  (intersection (equipment-allowed from-ter) (equipment-allowed to-ter)))

(defun allowed-nodes (pos target depth)
  (let ((ret '()))
    (loop for p in (neighbour-caves pos (floor (max 40 (* 1.5 (max (cord-x target) (cord-y target)))))) do
	 (loop for item in (transfer-caves (terrain pos target depth) (terrain p target depth)) do
	      (assert (and (>= (cord-x p) 0) (>= (cord-y p) 0)))
	      (push (cons item p) ret)))
    ret))

(defstruct cave-node
  (cord nil)
  (item nil)
  (cost most-positive-fixnum :type fixnum))

(defun best-path (start target depth)
  (declare (optimize (speed 3) (safety 1)))
  (let ((best (make-hash-table :test #'equalp))
	(to-visit (priority-queue:make-pqueue #'<))
	(best-path nil)
	(counter 0))
    (priority-queue:pqueue-push (make-cave-node :cord start :item 'torch :cost 0) 0 to-visit)
    (loop while (not (priority-queue:pqueue-empty-p to-visit)) do
	 (let ((current (priority-queue:pqueue-pop to-visit)))
	   (when (and (equalp target (cave-node-cord current)) (or (not best-path) (< (cave-node-cost current) (cave-node-cost best-path))))
	     (setf best-path current))
	   (let ((allowed-nodes (allowed-nodes (cave-node-cord current) target depth)))
	     (loop for allowed in allowed-nodes do
		  (let* ((a-item (car allowed))
			 (a-pos (cdr allowed))
			 (move-cost (move-cost (cave-node-item current) a-item))
			 (tot-cost (+ move-cost (cave-node-cost current))))
		    (assert (> move-cost 0))
		    (let ((b (gethash (cons a-pos a-item) best most-positive-fixnum)))
		      (when (< tot-cost b)
			(priority-queue:pqueue-push (make-cave-node :cord a-pos :item a-item :cost (+ (cave-node-cost current) move-cost))
						    (+ (cave-node-cost current) move-cost) to-visit)
			(setf (gethash (cons a-pos a-item) best) tot-cost))))))))
    best-path))

(defun solve-day22-part2 (target depth)
  (let ((ret (best-path (make-cord) target depth)))
    (with-slots (item cost) ret
      (if (eql 'torch item) cost (+ 7 cost)))))

(test day22-part2
  (is (= 1078 (solve-day22-part2 (make-cord :x 14 :y 785) 4080))))
