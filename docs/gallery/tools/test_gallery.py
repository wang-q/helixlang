import unittest

from gallery import statements_of


class DrawingTags(unittest.TestCase):
    def test_constructors_in_bindings_pipelines_and_blocks(self):
        code = """
        [1,2] | circle(3) as @c;
        draw group() {
            draw @c | with(fill='accent'); draw [4,5] | text("line()");
            each [1] as @i { draw point([@i,0],"p"); }
        }
        """
        self.assertEqual(statements_of(code), ["circle", "as", "draw", "group", "text", "each", "point"])

    def test_named_options_and_series_are_not_constructors(self):
        code = """options(grid=true) as @axis;
        draw chart([1,2],[30,40], x_axis=@axis)
            | line(x=[1,2], y=[2,4]) | scatter(x=[3], y=[4]);
        draw project() | point(p=[1,2,3]) | text(p=[2,3,4], text="A");
        draw rect([1,2],[3,4], text="label");"""
        self.assertEqual(statements_of(code), ["as", "draw", "chart", "project", "rect"])

    def test_bound_marks_are_groups_and_pic_can_be_a_parameter(self):
        code = "group([circle([0,0],3)]) as @dot; draw @dot; pic => @pic"
        self.assertEqual(statements_of(code), ["group", "circle", "as", "draw"])

    def test_clipping_is_a_group_option(self):
        code = "group([circle([0,0],5)], clip='w') as @g; draw @g;"
        self.assertEqual(statements_of(code), ["group", "circle", "as", "draw"])

    def test_page_options_and_trim_are_not_directives(self):
        code = """options(bbox=[[0,0],[8,3]]) as @paper;
        page @paper | with(left=1);
        trim(" x ") as @label;
        draw group(spacing=5) { draw text([1,2],@label); }
        page => @page"""
        self.assertEqual(statements_of(code), ["as", "page", "draw", "group", "text"])

    def test_opaque_tokens_are_not_tags(self):
        code = r'''// draw circle([0,0],4);
        q(rect\(\) ; each []) as @v;
        trim("draw sphere"); @line("arc()");
        draw text([0,0],'hello
        rect()');'''
        self.assertEqual(statements_of(code), ["as", "draw", "text"])
