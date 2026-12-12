(in-package :aoc18)

(defstruct pos3
  (x 0 :type fixnum)
  (y 0 :type fixnum)
  (z 0 :type fixnum))

(defun pos3-move (p1 p2)
  (make-pos3 :x (+ (pos3-x p1) (pos3-x p2))
	     :y (+ (pos3-y p1) (pos3-y p2))
	     :z (+ (pos3-z p1) (pos3-z p2))))

(defun pos3-m-dist (p1 p2)
  (+ (abs (- (pos3-x p1) (pos3-x p2)))
     (abs (- (pos3-y p1) (pos3-y p2)))
     (abs (- (pos3-z p1) (pos3-z p2)))))

(defstruct nanobot
  (pos3 nil :type pos3)
  (r 0 :type fixnum))

(defun bot-size (bot)
  (with-slots (r) bot
    (* r r r)))

(defun parse-nanobot (line)
  (cl-ppcre:register-groups-bind ((#'parse-integer x y z r)) ("pos=<(.*),(.*),(.*)>, r=(.*)" line)
    (make-nanobot :pos3 (make-pos3 :x x :y y :z z) :r r)))

(defun parse-day23-input (path)
  (mapcar #'parse-nanobot (read-lines path)))

(defun find-strongest-nanobot (bots)
  (let ((best nil))
    (loop for bot in bots do
	 (when (or (and best (> (nanobot-r bot) (nanobot-r best))) (null best))
	   (setf best bot)))
    best))

(defun in-range-of-bot (bot pos)
  (<= (pos3-m-dist (nanobot-pos3 bot) pos) (nanobot-r bot)))

(defun in-range (bot bots)
  (loop for b in bots when (in-range-of-bot bot (nanobot-pos3 b)) collecting bot))

(defun solve-day23-part1 (input)
  (length (in-range (find-strongest-nanobot input) input)))

(test day23-part1
  (is (= 433 (solve-day23-part1 (parse-day23-input "day23.input")))))

(defun in-range-pos (p bots)
  (loop for b in bots when (in-range-of-bot b p) counting b))

(defun max-radius-from-zero (bots)
  (let ((zero (make-pos3)))
    (loop for bot in bots maximizing (+ (nanobot-r bot) (pos3-m-dist zero (nanobot-pos3 bot))))))

(defun min-r (bots)
  (loop for b in bots minimizing (nanobot-r b)))

(defparameter *zero* (make-pos3))

(defparameter *3d-dirs* (list (make-pos3 :x 1) (make-pos3 :x -1)
			      (make-pos3 :y 1) (make-pos3 :y -1)
			      (make-pos3 :z 1) (make-pos3 :z -1)))

(defun pos3-times (p v)
  (with-slots (x y z) p
    (make-pos3 :x (* v x) :y (* v y) :z (* v z))))

(defun next-points (point delta &optional (from *zero*))
  (let ((dist (pos3-m-dist from point))
	(dirs (mapcar #'(lambda (p) (pos3-times p delta)) *3d-dirs*)))
    (remove-if-not #'(lambda (p) (> (pos3-m-dist from p) dist)) (mapcar #'(lambda (d) (pos3-move point d)) dirs))))

(defun next-frontier (points delta from)
  (remove-duplicates (mapcan #'(lambda (p) (next-points p delta from)) points) :test #'equalp))

(defun find-max (pos bots &optional (to-z most-positive-fixnum))
  (let ((to-zero to-z)
	(best 0)
	(best-pos *zero*)
	(set (lparallel:pmapcar #'(lambda (p) (cons (in-range-pos p bots) p)) pos)))
    (loop for p in set do
	 (when (> (car p) best)
	   (setf best (car p)
		 best-pos (cdr p)
		 to-zero (pos3-m-dist *zero* (cdr p))))
	 (when (and (= (car p) best) (< (pos3-m-dist *zero* (cdr p)) to-zero))
	   (setf to-zero (pos3-m-dist *zero* (cdr p))
		 best-pos (cdr p))))
    (values best best-pos to-zero)))

(defun find-best-for-step (bots delta turns start)
  (let ((current start)
	(to-zero most-positive-fixnum)
	(best-score 0))
    (loop for turn from 0 to turns do
	 (multiple-value-bind (score pos to-z) (find-frontiers-from bots delta turns current)
	   (if (or (> score best-score) (< to-z to-zero))
	       (setf current pos
		     to-zero to-z
		     best-score score))))
    current))

(defun find-frontiers-from (bots delta turns &optional (from *zero*))
  (let ((frontier (list from))
	(best 0)
	(best-pos)
	(to-zero most-positive-fixnum))
    (loop for turn from 1 to turns do
	 (let* ((next-f (next-frontier frontier delta from)))
	   (multiple-value-bind (val pos to-z) (find-max next-f bots to-zero)
	     (when (< best val)
	       (setf best val
		     best-pos pos))
	     (when (and (= best val) (< to-z to-zero))
	       (setf to-zero to-z
		     best-pos pos)))
	   (setf frontier next-f)))
    (values best best-pos to-zero)))

(defun solve-day23-part2 (input start-step)
  (let ((step start-step)
	(iter 10)
	(best *zero*))
    (block outer
      (loop do
	   (format t "best ~a; step: ~a; dist: ~a~%" best step (pos3-m-dist *zero* best))
	   (let ((next-best (find-best-for-step input step iter best))
		 (next-step (floor (/ step 2))))
	     (setf step next-step
		   best next-best)
	     (when (= 0 next-step)
	       (return-from outer)))))
    (pos3-m-dist *zero* best)))

(test day23-part2
  (is (= 107272899 (solve-day23-part2 (parse-day23-input "day23.input") 1000000))))
