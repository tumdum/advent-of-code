(in-package :aoc18)

(defmacro definstr-raw (name args &rest body)
  "Helper macro that replaces symbols from args in body. There are 2 cases:
If symbol 'x' is in args than it is replaced by (aref r 'x') in body and if args
contain list '(i x)' than symbol 'x' is left as is in body. "
  (labels ((clean-args (l)
	     (mapcar #'(lambda (a) (if (consp a) (cadr a) a)) l))
	   (make-expansion (arg)
	     (if (and (consp arg) (eq 'i (car arg)))
		 (cons (cadr arg) (cadr arg))
		 (cons arg `(aref r ,arg))))
	   (make-expansions (args)
	     (let ((map (make-hash-table :test #'equalp)))
	       (loop for arg in args do
		    (let ((exp (make-expansion arg)))
		      (setf (gethash (car exp) map) (cdr exp))))
	       map))
	   (replace-regs-access (arg map)
	     (cond
	       ((symbolp arg) (gethash arg map arg))
	       ((listp arg) (mapcar #'(lambda (a) (replace-regs-access a map)) arg))
	       (t arg))))
    (let* ((map (make-expansions args)))
      `(defun ,name (r ,@(clean-args args)) ,@(replace-regs-access body map)))))

(defmacro definstr (name args body)
  "Helper macro for defining instructions like those in puzzle. It uses definstr-raw to dereference registers.
   (definstr f (a b c) expr) translates to function declaration of f that stores result of evaluating expr into register c."
  `(definstr-raw ,name ,args (setf c ,body)))

(definstr addr (a b c)     (+ a b))
(definstr addi (a (i b) c) (+ a b))

(definstr mulr (a b c)     (* a b))
(definstr muli (a (i b) c) (* a b))

(definstr banr (a b c)     (logand a b))
(definstr bani (a (i b) c) (logand a b))

(definstr borr (a b c)     (logior a b))
(definstr bori (a (i b) c) (logior a b))

(definstr setr (a b c)     a)
(definstr seti ((i a) b c) a)

(definstr gtir ((i a) b c) (if (> a b) 1 0))
(definstr gtri (a (i b) c) (if (> a b) 1 0))
(definstr gtrr (a b c)     (if (> a b) 1 0))

(definstr eqir ((i a) b c) (if (= a b) 1 0))
(definstr eqri (a (i b) c) (if (= a b) 1 0))
(definstr eqrr (a b c)     (if (= a b) 1 0))

(defparameter *all-ops* (list #'addr #'addi #'mulr #'muli #'banr #'bani
			      #'borr #'bori #'setr #'seti
			      #'gtir #'gtri #'gtrr
			      #'eqir #'eqri #'eqrr))

(defun call-op-copy (state op a b c)
  (let ((copy (copy-seq state)))
    (funcall op copy a b c)
    copy))

(defun find-matching-op (start instr end)
  (let* ((a (nth 1 instr))
	 (b (nth 2 instr))
	 (c (nth 3 instr))
	 (ops '()))
    (loop for op in *all-ops* do
	 (when (equalp end (call-op-copy start op a b c))
	   (push op ops)))
    (values (length ops) ops)))

(defun solve-day16-part1 (input)
  (length (remove-if #'(lambda (l) (< l 3))
		     (mapcar #'(lambda (s) (apply #'find-matching-op s)) input))))

(test day16-part1
  (is (= 588 (solve-day16-part1 (read-day16-part1 "day16.part1.input")))))

(defun chunks (l)
  (let ((ret '()))
    (loop while (not (empty-p l)) do
	 (let* ((before (pop l))
		(state (pop l))
		(after (pop l)))
	   (push (list before state after) ret)))
    ret))

(defun parse-state (str)
  (mapcar #'parse-integer
	  (cl-ppcre:split ", "
			  (cl-ppcre:regex-replace "\\]"
						  (cl-ppcre:regex-replace ".*\\[" str "") ""))))

(defun parse-chunk (l)
  (let* ((before (parse-state (nth 0 l)))
	 (op (nth 1 l))
	 (after (parse-state (nth 2 l))))
    (list (make-array 4 :initial-contents before)
	  (mapcar #'parse-integer (cl-ppcre:split " " op))
	  (make-array 4 :initial-contents after))))

(defun read-day16-part1 (path)
  (let ((chunks (chunks (remove-if #'empty-p (read-lines path)))))
    (mapcar #'parse-chunk chunks)))

(defun find-opcodes-numbers (input)
  (let ((map (make-hash-table :test #'equalp)))
    (loop for state in input do
	 (let* ((new-cands (nth-value 1 (apply #'find-matching-op state)))
		(opcode (car (nth 1 state)))
		(old-cands (gethash opcode map new-cands))
		(intersection (intersection old-cands new-cands :test #'equalp))
		(first (car intersection)))
	   (setf (gethash opcode map) intersection)
	   (when (= 1 (length intersection))
	     (loop for op being the hash-key of map using (hash-value c) do
		  (unless (= opcode op)
		    (setf (gethash op map) (remove first c :test #'equalp)))))))
    
    map))

(defun read-day16-part2 (path)
  (mapcar #'(lambda (l) (mapcar #'parse-integer (cl-ppcre:split " " l))) (read-lines path)))

(defun solve-day16-part2 (p map)
  (let ((state (copy-seq #(0 0 0 0))))
    (loop for instr in p do
	 (apply (car (gethash (car instr) map)) state (cdr instr)))
    (aref state 0)))

(test day16-part2
  (is (= 627 (solve-day16-part2
	      (read-day16-part2 "day16.part2.input")
	      (find-opcodes-numbers (read-day16-part1 "day16.part1.input"))))))
