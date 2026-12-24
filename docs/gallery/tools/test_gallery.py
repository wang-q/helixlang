import unittest

from gallery import statements_of


class DrawingTags(unittest.TestCase):
    def test_constructors_in_bindings_pipelines_and_blocks(self):
        code = """
        [1,2] | circle(3) as @c;
        draw group() {
            draw @c | fill('accent'); draw [4,5] | text("line()");
            each [1] as @i { draw point([@i,0],"p"); }
        }
        """
        self.assertEqual(statements_of(code), ["circle", "as", "draw", "group", "text", "each", "point"])

    def test_series_and_node_text_are_modifiers(self):
        code = """options() | x_axis(options() | grid()) as @axis;
        draw chart([1,2],[3,4]) | style(@axis)
            | x_axis(options() | grid()) | line(options() | x([1,2]));
        draw project() | point(options() | p([1,2,3]));
        draw rect([1,2],[3,4]) | text("label");"""
        self.assertEqual(statements_of(code), ["as", "draw", "chart", "project", "rect"])

    def test_bound_marks_are_groups_and_pic_can_be_a_parameter(self):
        code = "group([circle([0,0],3)]) as @dot; draw @dot; pic => @pic"
        self.assertEqual(statements_of(code), ["group", "circle", "as", "draw"])

    def test_clipping_is_a_group_modifier(self):
        code = "clip(group([circle([0,0],5)]),'w') as @g; draw @g;"
        self.assertEqual(statements_of(code), ["group", "circle", "as", "draw"])

    def test_page_options_and_trim_are_not_directives(self):
        code = """options() | bbox([[0,0],[8,3]]) as @paper;
        page @paper | left(1);
        trim(" x ") as @label;
        draw group() | spacing(5) { draw text([1,2],@label); }
        page => @page"""
        self.assertEqual(statements_of(code), ["as", "page", "draw", "group", "text"])

    def test_opaque_tokens_are_not_tags(self):
        code = r'''// draw circle([0,0],4);
        q(rect\(\) ; each []) as @v;
        trim("draw sphere"); @line("arc()");
        draw text([0,0],'hello
        rect()');'''
        self.assertEqual(statements_of(code), ["as", "draw", "text"])
