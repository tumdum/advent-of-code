(in-package :aoc18)

(defun in-2d-array (arr pos)
  (with-slots (x y) pos
    (and (>= x 0) (>= y 0)
	 (< x (array-dimension arr 1)) (< y (array-dimension arr 0)))))

(defun adjecent-lumber (map pos)
  (let ((ret '()))
    (loop for dir in *dirs* do
	 (let ((adj (move-coord pos dir)))
	   (when (in-2d-array map adj)
	     (push (aref map (cord-y adj) (cord-x adj)) ret))))
    ret))

(defun next-lumber (map pos)
  (let* ((adj (adjecent-lumber map pos))
	 (trees (count #\| adj))
	 (lumber (count #\# adj))
	 (cur (aref map (cord-y pos) (cord-x pos))))
    (cond
      ((and (equalp #\. cur) (>= trees 3)) #\|)
      ((and (equalp #\| cur) (>= lumber 3)) #\#)
      ((and (equalp #\# cur) (>= lumber 1) (>= trees 1)) #\#)
      ((equalp #\# cur) #\.)
      (t cur))))

(defun lumber-turn (map)
  (let* ((h (array-dimension map 0))
	 (w (array-dimension map 1))
	 (new (make-array (list h w) :initial-element #\.)))
    (loop for y from 0 below h do
	 (loop for x from 0 below w do
	      (setf (aref new y x) (next-lumber map (make-cord :x x :y y)))))
    new))

(defun lumber-turns (map turns)
  (loop repeat (1+ turns) for c = map then (lumber-turn c) finally (return c)))

(defun lumber-scores (map)
  (let* ((h (array-dimension map 0))
	 (w (array-dimension map 1))
	 (trees 0)
	 (lumber 0))
    (loop for y from 0 below h do
	 (loop for x from 0 below w do
	      (let ((cur (aref map y x)))
		(cond
		  ((equalp #\| cur) (incf trees))
		  ((equalp #\# cur) (incf lumber))))))
    (values trees lumber)))

(defun lumber-score (map)
  (apply #'* (multiple-value-list (lumber-scores map))))

(defun solve-day18-part1 (map)
  (lumber-score (lumber-turns map 10)))

(test day18-part1
  (is (= 745008 (solve-day18-part1 (file->2darray "day18.input")))))

(defun lumber-print (map)
  (let* ((h (array-dimension map 0))
	 (w (array-dimension map 1)))
    (loop for y from 0 below h do
	 (loop for x from 0 below w do
	      (format t "~a" (aref map y x)))
	 (format t "~%"))))

(defun solve-day18-part2 (map &optional (target 1000000000))
  (let ((p (lumber-turns map 452))
	(rest (mod (- target 452) 28)))
    (assert (= 201019 (lumber-score p)))
    (lumber-score (lumber-turns p rest))))

(test day18-part2
  (is (= 219425 (solve-day18-part2 (file->2darray "day18.input")))))
