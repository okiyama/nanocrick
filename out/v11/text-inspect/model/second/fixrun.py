import fix2, runpy, sys
sys.argv = sys.argv[1:]; runpy.run_path(sys.argv[0], run_name='__main__')
