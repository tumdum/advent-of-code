(in-package :aoc18)

(defun solve-day21 ()
  (let* ((r0 0)
	 (r4 0)
	 (r5 0)
	 (seen (make-hash-table :test #'equalp))
	 (first nil)
	 (prev nil))
    (tagbody
     outer
       (setf r4 (logior r5 65536)
	     r5 13284195)
     inner
       (incf r5 (logand r4 255))
       (setf r5 (logand (* 65899 (logand r5 16777215)) 16777215))
       (when (<= 256 r4)
	 (setf r4 (floor (/ r4 256)))
	 (go inner))
       (unless first
	 (setf first r5))
       (when (= r5 r0)
	 (return-from solve-day21 (list r0 r4 r5)))       
       (if (gethash r5 seen)
	   (when (= 2 (incf (gethash r5 seen)))
	     (return-from solve-day21 (values first prev)))
	   (setf prev r5
		 (gethash r5 seen) 1))
       (go outer))))

(test day21
  (multiple-value-bind (part1 part2) (solve-day21)
    (is (= 7224964 part1))
    (is (= 13813247 part2))))
