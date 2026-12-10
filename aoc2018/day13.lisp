(in-package :aoc18)

(defun cart-decorate (c)
  (if (gethash c *track-dir*)
      (cons c 0)
      c))

(defun read-day13-input (path)
  (let* ((lines (mapcar #'(lambda (l) (mapcar #'cart-decorate (coerce l 'list))) (read-lines path)))
	 (h (length lines))
	 (w (length (car lines))))
    (make-array (list h w) :initial-contents lines)))

(defun print-tracks (tracks &optional (dir nil))
  (loop for y from 0 below (array-dimension tracks 0) do
       (loop for x from 0 below (array-dimension tracks 1) do
	    (if (consp (aref tracks y x))
		(format t "~a" (if dir (car (aref tracks y x)) (cdr (aref tracks y x))))
		(format t "~a" (aref tracks y x))))
       (format t "~%"))
  tracks)

(defun make-hash-from-pairs (pairs)
  (let ((h (make-hash-table :test #'equalp)))
    (loop for pair in pairs do
	 (setf (gethash (car pair) h) (cdr pair)))
    h))

(defparameter *track-dir* (make-hash-from-pairs
			   (list (cons #\> (make-cord :x 1 :y 0))
				 (cons #\< (make-cord :x -1 :y 0))
				 (cons #\v (make-cord :x 0 :y 1))
				 (cons #\^ (make-cord :x 0 :y -1)))))

(defparameter *turns* (make-hash-from-pairs
		       (list (cons (cons #\> #\\) #\v)
			     (cons (cons #\> #\/) #\^)
			     (cons (cons #\< #\\) #\^)
			     (cons (cons #\< #\/) #\v)
			     (cons (cons #\^ #\\) #\<)
			     (cons (cons #\^ #\/) #\>)
			     (cons (cons #\v #\\) #\>)
			     (cons (cons #\v #\/) #\<))))

(defparameter *inter* (make-hash-from-pairs
		       (list (cons (cons #\> 'left)  #\^)
			     (cons (cons #\> 'right) #\v)
			     (cons (cons #\< 'left)  #\v)
			     (cons (cons #\< 'right) #\^)
			     (cons (cons #\^ 'left)  #\<)
			     (cons (cons #\^ 'right) #\>)
			     (cons (cons #\v 'left)  #\>)
			     (cons (cons #\v 'right) #\<))))

(defun get-next-cart-char (cart next-track)
  (when (or (char-equal #\- next-track) (char-equal #\| next-track))
    (return-from get-next-cart-char (car cart)))
  (when (char-equal #\+ next-track)
    (let ((dir (cart-turn-direction cart)))
      (when (eq 'stright dir)
	(return-from get-next-cart-char (car cart)))
      (return-from get-next-cart-char (gethash (cons (car cart) dir) *inter*))))
  (gethash (cons (car cart) next-track) *turns*))

(defun is-cart (c)
  (consp c))

(defun is-turn (c)
  (char-equal #\+ c))

(defun cart-tick (cord track next-track orig)
  (declare (optimize (speed 3) (safety 1)))
  (let* ((cart (aref track (cord-y cord) (cord-x cord)))
	 (cart-char (car cart))
	 (next (move-coord cord (gethash cart-char *track-dir*)))
	 (next-track-part (aref orig (cord-y next) (cord-x next)))
	 (next-cart-char (get-next-cart-char cart next-track-part))
	 (crash (is-cart (aref next-track (cord-y next) (cord-x next))))
	 (next-cart-counter (if (char-equal #\+ next-track-part) (1+ (cdr cart)) (cdr cart))))
    (setf (aref next-track (cord-y cord) (cord-x cord)) (aref orig (cord-y cord) (cord-x cord))
	  (aref next-track (cord-y next) (cord-x next)) (cons next-cart-char next-cart-counter))
    (when crash
      (setf (aref next-track (cord-y next) (cord-x next)) (aref orig (cord-y next) (cord-x next))
	    (aref track (cord-y next) (cord-x next)) (aref orig (cord-y next) (cord-x next)))
      next)))

(defun tick-track (track orig)
  (declare (optimize (speed 3) (safety 1)))
  (let ((copy (cl-utilities:copy-array track))
	(crash nil))
    (loop for y from 0 below (array-dimension track 0) do
	 (loop for x from 0 below (array-dimension track 1) do
	      (when (is-cart (aref track y x))
		(let ((c (cart-tick (make-cord :x x :y y) track copy orig)))
		  (when (not crash)
		    (setf crash c))))))
    (values copy crash)))

(defun count-carts (tr)
  (declare (optimize (speed 3) (safety 1)))
  (let ((carts 0)
	(last nil))
    (declare (type fixnum carts))
    (loop for y from 0 below (array-dimension tr 0) do
	 (loop for x from 0 below (array-dimension tr 1) do
	      (when (is-cart (aref tr y x))
		(incf carts)
		(setf last (make-cord :x x :y y)))))
    (values carts last)))

(defun cart-turn-direction (cart)
  (case (mod (cdr cart) 3)
    (0 'left)
    (1 'stright)
    (2 'right)))

(defun is-empty-track (tr x y)
  (let ((xdim (array-dimension tr 1))
	(ydim (array-dimension tr 0)))
    (if (or (< x 0) (< y 0) (>= x xdim) (>= y ydim))
	t
	(equalp #\Space (aref tr y x)))))

(defun track-under-cart (tr x y)
  (if (or (is-empty-track tr (1- x) y) (is-empty-track tr (1+ x) y))
      #\|
      #\-))

(defun remove-carts (orig)
  (let ((tr (cl-utilities:copy-array orig)))
    (loop for y from 0 below (array-dimension tr 0) do
	 (loop for x from 0 below (array-dimension tr 1) do
	      (when (is-cart (aref tr y x))
		(setf (aref tr y x) (track-under-cart tr x y)))))
    tr))

(defun find-last-cart-standing (track origin steps &optional (stop-on-crash nil))
  (declare (optimize (speed 3) (safety 1)))
  (let ((current (cl-utilities:copy-array track))
	(first-crash nil))
    (loop for x from 0 below steps do
	 (multiple-value-bind (next crash) (tick-track current origin)
	   (setf current next)
	   (when (and crash (not first-crash))
	     (setf first-crash crash))
	   (when (and crash stop-on-crash)
	     (return-from find-last-cart-standing crash))
	   (multiple-value-bind (cartscount last) (count-carts next)
	     (when (= 1 cartscount)
	       (return-from find-last-cart-standing (values first-crash last))))))))

(defun solve-day13 (path)
  (let* ((track (read-day13-input path))
	 (clean (remove-carts (cl-utilities:copy-array track))))
    (find-last-cart-standing track clean 90000)))

(test day13
  (multiple-value-bind (part1 part2) (solve-day13 "day13.input")
    (is (equalp (make-cord :x 109 :y 23) part1))
    (is (equalp (make-cord :x 137 :y 101) part2))))


      
